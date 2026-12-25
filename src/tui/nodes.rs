//! The tree as connected boxes: one node at the top, and the levels below it that fit.

use super::{
    COLORS, NEWEST,
    canvas::{Canvas, GREY, PLAIN, Rect, colored},
    replay::{Placed, Replay, number},
    state::State,
};
use crate::{
    data::CLASSES,
    tree::{Counts, gini_impurity, majority},
};

const BOX_HEIGHT: usize = 6;
const MIN_BOX_WIDTH: usize = 16;
const MAX_BOX_WIDTH: usize = 30;

pub fn draw(canvas: &mut Canvas, area: Rect, replay: &Replay, state: &State) {
    let title = format!("Tree {}: {}", state.tree + 1, describe_path(replay, state));
    let inside = canvas.panel(area, &title, "");
    super::draw_legend(canvas, area, None, "gini 0 = not mixed");

    let nodes = &replay.trees[state.tree];
    // Every level but the first needs one more line, for the branches.
    let by_height = (inside.height + 1) / (BOX_HEIGHT + 1);
    let by_width = (inside.width / MIN_BOX_WIDTH).ilog2() as usize + 1;
    let levels = by_height.min(by_width);

    let mut row = vec![Some(state.path[state.path.len() - 1])];
    for level in 0..levels {
        let top = inside.y + level * (BOX_HEIGHT + 1);
        let slot = inside.width / row.len();
        let width = (slot - 1).min(MAX_BOX_WIDTH);
        let mut below = Vec::new();

        for (i, node) in row.iter().enumerate() {
            let Some(index) = node.filter(|&index| index < state.shown) else {
                below.extend([None, None]);
                continue;
            };
            let left = inside.x + i * slot;
            let place = Rect {
                x: left + slot / 2 - width / 2,
                y: top,
                width,
                height: BOX_HEIGHT,
            };
            let newest = index + 1 == state.shown && !state.tree_done(replay);
            draw_box(canvas, place, &nodes[index], replay, newest);

            let Some(question) = &nodes[index].question else {
                below.extend([None, None]);
                continue;
            };
            below.extend([Some(index + 1), Some(question.right)]);
            if level + 1 < levels {
                draw_branches(canvas, left, top + BOX_HEIGHT, slot);
            }
        }
        row = below;
    }
}

/// The answers that lead from the root to the node at the top. The last ones matter most, so
/// they come first.
fn describe_path(replay: &Replay, state: &State) -> String {
    let nodes = &replay.trees[state.tree];
    let mut steps = Vec::new();
    for pair in state.path.windows(2) {
        if let Some(question) = &nodes[pair[0]].question {
            let answer = if pair[1] == pair[0] + 1 { "≤" } else { ">" };
            let name = &replay.columns[question.feature];
            steps.push(format!("{name} {answer} {}", number(question.value)));
        }
    }
    if steps.is_empty() {
        return "from the root".to_string();
    }
    steps.reverse();
    format!("eggs with {}", steps.join(", "))
}

fn draw_branches(canvas: &mut Canvas, left: usize, y: usize, slot: usize) {
    let half = slot / 2;
    let (yes, middle, no) = (left + half / 2, left + half, left + half + half / 2);
    for x in yes..=no {
        canvas.set(x, y, '─', colored(GREY));
    }
    canvas.set(yes, y, '┌', colored(GREY));
    canvas.set(middle, y, '┴', colored(GREY));
    canvas.set(no, y, '┐', colored(GREY));
    for (x, text) in [((yes + middle) / 2 - 1, "yes"), ((middle + no) / 2, "no")] {
        for (i, symbol) in text.chars().enumerate() {
            canvas.set(x + i, y, symbol, PLAIN);
        }
    }
}

/// Draws one node: what kind it is, what it asks or predicts, and its eggs.
fn draw_box(canvas: &mut Canvas, area: Rect, node: &Placed, replay: &Replay, newest: bool) {
    let class = majority(&node.counts);
    let eggs = node.eggs();
    let (first, second) = match &node.question {
        Some(question) => (
            replay.columns[question.feature].clone(),
            format!("≤ {}?", number(question.value)),
        ),
        None => (
            format!("Predicts {}", CLASSES[class]),
            format!(
                "{:.0}% of its eggs",
                100.0 * node.counts[class] as f64 / eggs as f64
            ),
        ),
    };
    // Each kind of node has its own border: corners, then the horizontal and vertical lines.
    let (kind, border) = match (&node.question, node.depth) {
        (None, _) => ("Leaf", ['╭', '╮', '╰', '╯', '─', '│']),
        (_, 0) => ("Root", ['╔', '╗', '╚', '╝', '═', '║']),
        _ => ("Internal node", ['┌', '┐', '└', '┘', '─', '│']),
    };
    let color = match &node.question {
        _ if newest => NEWEST,
        None => COLORS[class],
        Some(_) => GREY,
    };
    canvas.border(area, border, colored(color));
    let title = Rect {
        x: area.x + 2,
        width: area.width - 3,
        ..area
    };
    canvas.text(title, 0, &format!(" {kind} "), PLAIN);

    let inside = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width - 2,
        height: area.height - 2,
    };
    let mut size = format!("{eggs} eggs, gini {:.2}", gini_impurity(&node.counts));
    if size.chars().count() > inside.width {
        size = format!("{eggs} eggs");
    }
    for (row, text) in [first, second, size].iter().enumerate() {
        canvas.text(inside, row, text, PLAIN);
    }
    // The last line shows how the eggs are divided over the classes.
    for spot in 0..inside.width {
        let class = class_at(&node.counts, spot, inside.width);
        canvas.set(inside.x + spot, inside.y + 3, '■', colored(COLORS[class]));
    }
}

/// The class at one spot of a bar that is divided by class share.
fn class_at(counts: &Counts, spot: usize, width: usize) -> usize {
    let total: usize = counts.iter().sum();
    let egg = (2 * spot + 1) * total / (2 * width);
    let mut seen = 0;
    for (class, count) in counts.iter().enumerate() {
        seen += count;
        if egg < seen {
            return class;
        }
    }
    majority(counts)
}
