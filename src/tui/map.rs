//! The whole tree as rows of bars. A bar is as wide as its share of the eggs, with its two
//! halves right below it.

use super::{
    COLORS, MIXED, NEWEST,
    canvas::{Canvas, Color, GREY, Rect, colored, filled},
    replay::{Placed, Replay},
    state::State,
};
use crate::{
    data::CLASSES,
    tree::{Counts, majority},
};

const DIMMED: Color = (75, 75, 75);

/// Draws the map with a line of news about the newest node below it.
pub fn draw(canvas: &mut Canvas, area: Rect, replay: &Replay, state: &State) {
    let nodes = &replay.trees[state.tree];
    let title = format!("Tree {} of {}", state.tree + 1, replay.trees.len());
    let note = format!("node {} of {}", state.shown, nodes.len());
    let inside = canvas.panel(area, &title, &note);
    super::draw_legend(canvas, area, Some(("mixed", MIXED)), "wider = more eggs");

    let (bars, news) = inside.split_top(inside.height - 1);
    draw_bars(canvas, bars, replay, state, None);

    let newest = &nodes[state.shown - 1];
    let text = if state.tree_done(replay) {
        let accuracy = 100.0 * replay.alone[state.tree];
        format!("Finished: {accuracy:.1}% right on test eggs by itself")
    } else if let Some(question) = &newest.question {
        format!(
            "{}  yes: {} eggs, no: {}",
            replay.ask(question),
            question.yes,
            newest.eggs() - question.yes
        )
    } else {
        let class = CLASSES[majority(&newest.counts)];
        format!("Leaf: {} eggs, answers {class}", newest.eggs())
    };
    canvas.text(news, 0, &text, colored(GREY));
}

/// Draws the bars. With a path, only the nodes on it are lit.
pub fn draw_bars(
    canvas: &mut Canvas,
    area: Rect,
    replay: &Replay,
    state: &State,
    path: Option<&[usize]>,
) {
    let nodes = &replay.trees[state.tree];
    let total = nodes[0].eggs();
    let column = |egg: usize| (egg * area.width + total / 2) / total;
    // With two lines per level, the text goes above the bar.
    let lines = if area.height >= 2 * replay.levels {
        2
    } else {
        1
    };

    let mut order: Vec<usize> = (0..state.shown).collect();
    if let Some(path) = path {
        order.extend(path); // again on top, so that no other bar covers them
    }
    for (i, index) in order.into_iter().enumerate() {
        let node = &nodes[index];
        let lit = i >= state.shown;
        let from = column(node.start).min(area.width - 1);
        let mut size = column(node.start + node.eggs()) - column(node.start);
        if lit {
            size = size.max(1);
        }
        if size == 0 {
            continue; // too few eggs for one column
        }

        let newest = index + 1 == state.shown && !state.tree_done(replay);
        let color = match path {
            Some(_) if !lit => DIMMED,
            _ if newest => NEWEST,
            _ => color_of(&node.counts),
        };
        let top = area.y + node.depth * lines;
        let bar = top + lines - 1;
        for x in from..from + size - 1 {
            canvas.set(area.x + x, bar, ' ', filled(color));
        }
        // The last column is only partly filled, which leaves a gap before the next bar.
        canvas.set(area.x + from + size - 1, bar, '▊', colored(color));

        if path.is_none() {
            canvas.label(area.x + from, top, &label(node, replay, size - 1));
        }
    }
}

/// The color of the most common class, greyer the more mixed the eggs are.
fn color_of(counts: &Counts) -> Color {
    let class = majority(counts);
    let share = counts[class] as f64 / counts.iter().sum::<usize>() as f64;
    let even = 1.0 / counts.len() as f64; // the share when all classes are equally common
    let purity = (share - even) / (1.0 - even);
    let blend = |grey: u8, full: u8| {
        (f64::from(grey) + purity * (f64::from(full) - f64::from(grey))).round() as u8
    };
    let (r, g, b) = COLORS[class];
    (blend(MIXED.0, r), blend(MIXED.1, g), blend(MIXED.2, b))
}

/// The longest description of a node that fits in the given width.
fn label(node: &Placed, replay: &Replay, width: usize) -> String {
    let options = match &node.question {
        Some(question) => [
            replay.ask(question),
            replay.columns[question.feature].clone(),
        ],
        None => {
            let class = CLASSES[majority(&node.counts)];
            [format!("→ {class}"), class.to_string()]
        }
    };
    options
        .into_iter()
        .find(|text| text.chars().count() <= width)
        .unwrap_or_default()
}
