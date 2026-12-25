//! Follows one test egg: its way through the current tree, and how all trees voted.

use super::{
    COLORS,
    canvas::{Canvas, GREY, PLAIN, Rect, colored, filled},
    map,
    replay::{Replay, number},
    state::State,
};
use crate::{data::CLASSES, tree::majority};

const VOTES_HEIGHT: usize = CLASSES.len() + 3;

pub fn draw(canvas: &mut Canvas, area: Rect, replay: &Replay, state: &State) {
    let path = replay.path_of(state.egg, state.tree);
    let steps_height = replay.levels + 2;
    let (steps, rest) = area.split_top(steps_height);
    draw_steps(canvas, steps, replay, state, &path);

    // The map only fits on taller screens.
    let map_height = rest.height.saturating_sub(VOTES_HEIGHT);
    let (map_area, votes) = if map_height >= replay.levels + 2 {
        rest.split_top(map_height.min(2 * replay.levels + 2))
    } else {
        rest.split_top(0)
    };
    if map_area.height > 0 {
        let inside = canvas.panel(map_area, "Where that is in the tree", "");
        map::draw_bars(canvas, inside, replay, state, Some(&path));
    }
    let (votes, _) = votes.split_top(VOTES_HEIGHT);
    draw_votes(canvas, votes, replay, state);
}

fn draw_steps(canvas: &mut Canvas, area: Rect, replay: &Replay, state: &State, path: &[usize]) {
    let (features, _) = &replay.eggs[state.egg];
    let title = format!("Egg {} in tree {}", state.egg + 1, state.tree + 1);
    let inside = canvas.panel(area, &title, "");

    for (row, &index) in path.iter().enumerate() {
        let node = &replay.trees[state.tree][index];
        if let Some(question) = &node.question {
            let value = features[question.feature];
            let answer = if value <= question.value { "yes" } else { "no" };
            canvas.spans(
                inside,
                row,
                &[
                    (&format!(" {:<30}", replay.ask(question)), PLAIN),
                    (&format!("it has {:<7}", number(value)), colored(GREY)),
                    (answer, PLAIN),
                ],
            );
        } else {
            let class = majority(&node.counts);
            let share = 100.0 * node.counts[class] as f64 / node.eggs() as f64;
            canvas.spans(
                inside,
                row,
                &[
                    (" ■ ", colored(COLORS[class])),
                    (
                        &format!("This tree says {}", CLASSES[class]),
                        super::canvas::BOLD,
                    ),
                    (
                        &format!("  ({share:.0}% of {} similar eggs)", node.eggs()),
                        colored(GREY),
                    ),
                ],
            );
        }
    }
}

fn draw_votes(canvas: &mut Canvas, area: Rect, replay: &Replay, state: &State) {
    let votes = &replay.votes[state.egg];
    let answer = majority(votes);
    let (_, really) = replay.eggs[state.egg];
    let title = format!("How all {} trees voted", replay.trees.len());
    let inside = canvas.panel(area, &title, "");

    let longest = inside.width.saturating_sub(18);
    for (class, name) in CLASSES.iter().enumerate() {
        let bar = votes[class] * longest / replay.trees.len();
        let from = canvas.text(inside, class, &format!(" {name:<10}"), PLAIN);
        for x in 0..bar {
            canvas.set(from + x, inside.y + class, ' ', filled(COLORS[class]));
        }
        let after = inside.split_left(from + bar - inside.x).1;
        canvas.text(after, class, &format!(" {}", votes[class]), PLAIN);
    }

    let verdict = if answer == really {
        "✓ right".to_string()
    } else {
        format!("✗ wrong, it was {}", CLASSES[really])
    };
    canvas.spans(
        inside,
        CLASSES.len(),
        &[
            (
                &format!(" The forest says {}  ", CLASSES[answer]),
                super::canvas::BOLD,
            ),
            (&verdict, PLAIN),
        ],
    );
}
