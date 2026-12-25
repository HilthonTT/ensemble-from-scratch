//! A line chart of the forest's accuracy after each finished tree, drawn with braille dots.

use super::{
    canvas::{ACCENT, Canvas, GREY, PLAIN, Rect, colored},
    replay::Replay,
    state::State,
};

const AXIS_WIDTH: usize = 5;

pub fn draw(canvas: &mut Canvas, area: Rect, replay: &Replay, state: &State) {
    let note = match state.finished {
        0 => String::new(),
        n => {
            let trees = if n == 1 { "tree" } else { "trees" };
            format!(
                "{:.1}% with {n} {trees} voting",
                100.0 * replay.together[n - 1]
            )
        }
    };
    let inside = canvas.panel(area, "Forest accuracy on test eggs", &note);
    let (axis, plot) = inside.split_left(AXIS_WIDTH);
    let (plot, below) = plot.split_top(plot.height - 1);

    // Round the axis outwards to steps of 5%, over all trees, so it never moves.
    let lowest = replay.together.iter().copied().fold(1.0, f64::min);
    let highest = replay.together.iter().copied().fold(0.0, f64::max);
    let bottom = (lowest * 20.0).floor() / 20.0;
    let top = ((highest * 20.0).ceil() / 20.0).max(bottom + 0.05);
    canvas.text(axis, 0, &format!("{:>3.0}%", 100.0 * top), colored(GREY));
    let lowest_row = plot.height - 1;
    canvas.text(
        axis,
        lowest_row,
        &format!("{:>3.0}%", 100.0 * bottom),
        colored(GREY),
    );
    for y in 0..plot.height {
        canvas.set(plot.x - 1, plot.y + y, '│', colored(GREY));
    }
    let end = format!("{} trees", replay.trees.len());
    canvas.text(below, 0, "1", colored(GREY));
    let right = below.split_left(below.width - end.len()).1;
    canvas.text(right, 0, &end, colored(GREY));

    let (dots_x, dots_y) = (plot.width * 2, plot.height * 4);
    let last = replay.together.len() - 1;
    let mut cells = vec![0u32; plot.width * plot.height];
    let mut previous = None;
    let tree_at = |x: usize| (x * last + (dots_x - 1) / 2) / (dots_x - 1);

    for x in 0..dots_x {
        let tree = tree_at(x);
        if tree >= state.finished {
            break;
        }
        let share = (top - replay.together[tree]) / (top - bottom);
        let y = (share * (dots_y - 1) as f64).round() as usize;
        let before = previous.replace(y).unwrap_or(y);
        for y in y.min(before)..=y.max(before) {
            // Bit of each dot in a braille character, by row and then column.
            const DOTS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
            cells[y / 4 * plot.width + x / 2] |= DOTS[y % 4][x % 2];
        }
    }

    for (i, bits) in cells.into_iter().enumerate() {
        let (x, y) = (i % plot.width, i / plot.width);
        // The current tree stands out, so you can see where you are.
        let here = tree_at(2 * x) <= state.tree && state.tree <= tree_at(2 * x + 1);
        let style = if here { colored(ACCENT) } else { PLAIN };
        if bits != 0 {
            let symbol = char::from_u32(0x2800 + bits).unwrap_or(' ');
            canvas.set(plot.x + x, plot.y + y, symbol, style);
        }
    }
}
