//! Replays in the terminal how the forest grew, one split at a time.

use crate::{
    data::{CLASSES, Row},
    forest::RandomForest,
    metrics,
    tree::{Counts, Node, gini_impurity, majority},
};
use std::{
    error::Error,
    io::{self, IsTerminal, Read, Write},
    process::{Command, Stdio},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

type Color = (u8, u8, u8);

/// One color per class, chosen to stay distinct for colorblind readers.
const COLORS: [Color; CLASSES.len()] = [(0, 168, 136), (231, 102, 36), (51, 140, 237)];
const MIXED: Color = (120, 120, 120);
const INK: Color = (11, 11, 11);
const NEWEST: Color = (239, 239, 239);
const BORDER: Color = (130, 130, 130);

/// Milliseconds between two frames, from slow to fast.
const SPEEDS: [u64; 6] = [400, 200, 100, 50, 25, 12];
const MIN_WIDTH: usize = 64;
const MAP_KEYS: &str = "tab nodes   space pause   ←/→ trees   +/- speed   q quit";
const NODE_KEYS: &str = "tab map   ← yes   → no   ↑ up   n/p trees   space pause   q quit";

/// A node placed on screen: its level, and where its eggs sit in a row of all the tree's eggs.
struct Placed {
    depth: usize,
    start: usize,
    counts: Counts,
    question: Option<Question>,
}

struct Question {
    feature: usize,
    value: f64,
    /// Eggs that answer yes and go left.
    yes: usize,
    /// Where the right child is in the list. The left child always comes right after its parent.
    right: usize,
}

impl Placed {
    fn eggs(&self) -> usize {
        self.counts.iter().sum()
    }
}

/// Lists the nodes in the order the tree was built: each node, then its left side, then its right.
fn place(node: &Node, depth: usize, start: usize, nodes: &mut Vec<Placed>) {
    match node {
        Node::Leaf { counts, .. } => nodes.push(Placed {
            depth,
            start,
            counts: *counts,
            question: None,
        }),
        Node::Internal {
            counts,
            feature,
            value,
            left,
            right,
        } => {
            let (Node::Internal {
                counts: went_left, ..
            }
            | Node::Leaf {
                counts: went_left, ..
            }) = left.as_ref();
            let yes = went_left.iter().sum();
            nodes.push(Placed {
                depth,
                start,
                counts: *counts,
                question: Some(Question {
                    feature: *feature,
                    value: *value,
                    yes,
                    right: 0, // known once the left side is placed
                }),
            });
            let parent = nodes.len() - 1;
            place(left, depth + 1, start, nodes);
            let next = nodes.len();
            if let Some(question) = &mut nodes[parent].question {
                question.right = next;
            }
            place(right, depth + 1, start + yes, nodes);
        }
    }
}

/// Everything the replay needs, worked out before it starts.
struct Replay<'a> {
    columns: &'a [String],
    trees: Vec<Vec<Placed>>,
    levels: usize,
    /// Test accuracy of each tree on its own.
    alone: Vec<f64>,
    /// Test accuracy of the vote between the first tree up to each tree.
    together: Vec<f64>,
}

impl<'a> Replay<'a> {
    fn new(forest: &RandomForest, columns: &'a [String], test: &[Row]) -> Self {
        let trees: Vec<Vec<Placed>> = forest
            .trees
            .iter()
            .map(|tree| {
                let mut nodes = Vec::new();
                place(&tree.root, 0, 0, &mut nodes);
                nodes
            })
            .collect();
        let deepest = trees.iter().flatten().map(|node| node.depth).max();

        let mut votes = vec![Counts::default(); test.len()];
        let together = forest
            .trees
            .iter()
            .map(|tree| {
                for (votes, (features, _)) in votes.iter_mut().zip(test) {
                    votes[tree.predict(features)] += 1;
                }
                let right = votes
                    .iter()
                    .zip(test)
                    .filter(|(votes, (_, label))| majority(votes) == *label)
                    .count();
                right as f64 / test.len() as f64
            })
            .collect();

        Replay {
            columns,
            levels: deepest.unwrap_or(0) + 1,
            alone: forest
                .trees
                .iter()
                .map(|tree| metrics::accuracy(test, |features| tree.predict(features)))
                .collect(),
            together,
            trees,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Key {
    Left,
    Right,
    Up,
    Char(u8),
}

/// Splits what the terminal sent into keys. Special keys start with ESC [ or ESC O, and end
/// with a letter or ~. Only the left, right and up arrows matter here.
fn parse_keys(mut bytes: &[u8]) -> Vec<Key> {
    let mut keys = Vec::new();
    while let Some((&first, rest)) = bytes.split_first() {
        bytes = rest;
        if first != 0x1b {
            keys.push(Key::Char(first));
        } else if let [b'[' | b'O', code @ ..] = rest {
            let end = code.iter().position(|byte| (0x40..=0x7e).contains(byte));
            match end.map(|end| code[end]) {
                Some(b'A') => keys.push(Key::Up),
                Some(b'C') => keys.push(Key::Right),
                Some(b'D') => keys.push(Key::Left),
                _ => {}
            }
            bytes = &code[end.map_or(code.len(), |end| end + 1)..];
        }
    }
    keys
}

/// Where the replay is now.
struct State {
    tree: usize,
    /// How many nodes of the current tree are visible.
    shown: usize,
    paused: bool,
    speed: usize,
    /// Show the nodes as boxes instead of the map of bars.
    show_nodes: bool,
    /// The way from the root to the node at the top of the node view.
    path: Vec<usize>,
}

impl State {
    fn start(speed: usize, show_nodes: bool) -> Self {
        State {
            tree: 0,
            shown: 1,
            paused: false,
            speed,
            show_nodes,
            path: vec![0],
        }
    }

    fn tree_done(&self, replay: &Replay) -> bool {
        self.shown == replay.trees[self.tree].len()
    }

    fn all_done(&self, replay: &Replay) -> bool {
        self.tree + 1 == replay.trees.len() && self.tree_done(replay)
    }

    /// Grows the first tree node by node, and later trees faster and faster.
    fn advance(&mut self, replay: &Replay) {
        if !self.tree_done(replay) {
            let step = (self.tree + 1).pow(2);
            self.shown = (self.shown + step).min(replay.trees[self.tree].len());
        } else if !self.all_done(replay) {
            self.tree += 1;
            self.shown = 1;
            self.path = vec![0];
        }
    }

    /// Jumps to a fully grown tree and stays there.
    fn browse(&mut self, tree: usize, replay: &Replay) {
        self.tree = tree;
        self.shown = replay.trees[tree].len();
        self.paused = true;
        self.path = vec![0];
    }

    /// Moves the node view down to the yes or no side, if that node has grown.
    fn descend(&mut self, yes: bool, replay: &Replay) {
        let node = self.path[self.path.len() - 1];
        if let Some(question) = &replay.trees[self.tree][node].question {
            let child = if yes { node + 1 } else { question.right };
            if child < self.shown {
                self.path.push(child);
            }
        }
        self.paused = true;
    }

    /// Reacts to a key. Returns false to quit.
    fn press(&mut self, key: Key, replay: &Replay) -> bool {
        match key {
            Key::Char(b'q' | 3) => return false, // 3 is Ctrl+C
            Key::Char(b' ') if self.all_done(replay) => {
                *self = State::start(self.speed, self.show_nodes)
            }
            Key::Char(b' ') => self.paused = !self.paused,
            Key::Char(b'+' | b'=') => self.speed = (self.speed + 1).min(SPEEDS.len() - 1),
            Key::Char(b'-') => self.speed = self.speed.saturating_sub(1),
            Key::Char(b'\t') => self.show_nodes = !self.show_nodes,
            Key::Left if self.show_nodes => self.descend(true, replay),
            Key::Right if self.show_nodes => self.descend(false, replay),
            Key::Up if self.show_nodes => {
                self.path.truncate((self.path.len() - 1).max(1));
                self.paused = true;
            }
            Key::Right | Key::Char(b'n') => {
                self.browse((self.tree + 1).min(replay.trees.len() - 1), replay)
            }
            Key::Left | Key::Char(b'p') => self.browse(self.tree.saturating_sub(1), replay),
            _ => {}
        }
        true
    }
}

#[derive(Clone, Copy)]
struct Cell {
    symbol: char,
    text: Option<Color>,
    fill: Option<Color>,
}

const EMPTY: Cell = Cell {
    symbol: ' ',
    text: None,
    fill: None,
};

fn paint(cells: &[Cell]) -> String {
    let mut line = String::new();
    for cell in cells {
        line += "\x1b[0m";
        if let Some((r, g, b)) = cell.text {
            line += &format!("\x1b[38;2;{r};{g};{b}m");
        }
        if let Some((r, g, b)) = cell.fill {
            line += &format!("\x1b[48;2;{r};{g};{b}m");
        }
        line.push(cell.symbol);
    }
    line + "\x1b[0m"
}

fn clip(text: &str, width: usize) -> String {
    text.chars().take(width).collect()
}

fn dim(text: &str) -> String {
    format!("\x1b[2m{text}\x1b[0m")
}

fn bold(text: &str) -> String {
    format!("\x1b[1m{text}\x1b[0m")
}

fn number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The longest description of a node that fits in the given width.
fn label(node: &Placed, columns: &[String], width: usize) -> String {
    let options = match &node.question {
        Some(question) => {
            let name = &columns[question.feature];
            vec![
                format!("{name} ≤ {}?", number(question.value)),
                name.clone(),
            ]
        }
        None => {
            let class = CLASSES[majority(&node.counts)];
            vec![format!("→ {class}"), class.to_string()]
        }
    };
    options
        .into_iter()
        .find(|text| text.chars().count() <= width)
        .unwrap_or_default()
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

/// Each level is a row of bars. A bar is as wide as its share of the eggs, with its two
/// halves right below it. With two lines per level, the text goes above the bar.
fn draw_tree(replay: &Replay, state: &State, width: usize, lines_per_level: usize) -> Vec<String> {
    let nodes = &replay.trees[state.tree];
    let total = nodes[0].eggs();
    let column = |egg: usize| (egg * width + total / 2) / total;
    let mut grid = vec![vec![EMPTY; width]; replay.levels * lines_per_level];

    for (i, node) in nodes[..state.shown].iter().enumerate() {
        let from = column(node.start);
        let size = column(node.start + node.eggs()) - from;
        if size == 0 {
            continue; // too few eggs for one column
        }
        let newest = i + 1 == state.shown && !state.tree_done(replay);
        let color = if newest {
            NEWEST
        } else {
            color_of(&node.counts)
        };
        let bar = node.depth * lines_per_level + lines_per_level - 1;

        for spot in 0..size {
            // The last column is only partly filled, which leaves a gap before the next bar.
            grid[bar][from + spot] = if spot + 1 == size {
                Cell {
                    symbol: '▊',
                    text: Some(color),
                    fill: None,
                }
            } else {
                Cell {
                    symbol: ' ',
                    text: Some(INK),
                    fill: Some(color),
                }
            };
        }

        let row = node.depth * lines_per_level;
        for (spot, symbol) in label(node, replay.columns, size - 1).chars().enumerate() {
            grid[row][from + spot].symbol = symbol;
        }
    }
    grid.iter().map(|row| paint(row)).collect()
}

const BOX_HEIGHT: usize = 6;

/// The answers that lead from the root to the node at the top. Drops the first ones if needed.
fn describe_path(replay: &Replay, state: &State, width: usize) -> String {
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
        return "At the root. Yes goes left, no goes right.".to_string();
    }

    let mut text = format!("Eggs with {}", steps.join(", "));
    while text.chars().count() > width && steps.len() > 1 {
        steps.remove(0);
        text = format!("Eggs with … {}", steps.join(", "));
    }
    clip(&text, width)
}

fn write_text(row: &mut [Cell], from: usize, text: &str, color: Option<Color>) {
    for (cell, symbol) in row[from..].iter_mut().zip(text.chars()) {
        *cell = Cell {
            symbol,
            text: color,
            fill: None,
        };
    }
}

/// Shortens text that does not fit, ending it with an ellipsis.
fn shorten(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        text.to_string()
    } else {
        clip(text, width - 1) + "…"
    }
}

/// Draws one node in a box: what kind it is, what it asks or predicts, and its eggs.
fn draw_box(
    grid: &mut [Vec<Cell>],
    (left, top): (usize, usize),
    width: usize,
    node: &Placed,
    columns: &[String],
    newest: bool,
) {
    let class = majority(&node.counts);
    let eggs = node.eggs();
    let (first, second) = match &node.question {
        Some(question) => (
            columns[question.feature].clone(),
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
        Some(_) => BORDER,
    };

    let inside = width - 2;
    let line = |start: char, end: char| {
        let middle: String = std::iter::repeat_n(border[4], inside).collect();
        format!("{start}{middle}{end}")
    };
    write_text(
        &mut grid[top],
        left,
        &line(border[0], border[1]),
        Some(color),
    );
    let title = format!(" {} ", shorten(kind, inside - 4));
    write_text(&mut grid[top], left + 2, &title, None);
    let bottom = top + BOX_HEIGHT - 1;
    write_text(
        &mut grid[bottom],
        left,
        &line(border[2], border[3]),
        Some(color),
    );

    let gini = format!("{eggs} eggs, gini {:.2}", gini_impurity(&node.counts));
    let size = if gini.chars().count() <= inside {
        gini
    } else {
        format!("{eggs} eggs")
    };
    for (i, text) in [first, second, size, String::new()].iter().enumerate() {
        let row = &mut grid[top + 1 + i];
        write_text(row, left, &border[5].to_string(), Some(color));
        write_text(row, left + 1, &shorten(text, inside), None);
        write_text(row, left + width - 1, &border[5].to_string(), Some(color));
    }
    // The last line shows how the eggs are divided over the classes.
    for spot in 0..inside {
        let class = class_at(&node.counts, spot, inside);
        write_text(
            &mut grid[bottom - 1],
            left + 1 + spot,
            "■",
            Some(COLORS[class]),
        );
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

/// The node at the end of the path, with the levels below it that fit on the screen.
fn draw_nodes(replay: &Replay, state: &State, width: usize, height: usize) -> Vec<String> {
    const MIN_BOX: usize = 16;
    let nodes = &replay.trees[state.tree];
    // Every level but the first needs one more line, for the branches.
    let by_height = (height + 1) / (BOX_HEIGHT + 1);
    let by_width = (width / MIN_BOX).ilog2() as usize + 1;
    let levels = by_height.min(by_width);
    let mut grid = vec![vec![EMPTY; width]; levels * (BOX_HEIGHT + 1) - 1];

    let mut row = vec![Some(state.path[state.path.len() - 1])];
    for level in 0..levels {
        let top = level * (BOX_HEIGHT + 1);
        let slot = width / row.len();
        let middle = |i: usize| i * slot + slot / 2;
        let box_width = (slot - 1).min(30);
        let mut below = Vec::new();

        for (i, node) in row.iter().enumerate() {
            let Some(index) = node.filter(|&index| index < state.shown) else {
                below.extend([None, None]);
                continue;
            };
            let newest = index + 1 == state.shown && !state.tree_done(replay);
            let corner = (middle(i) - box_width / 2, top);
            draw_box(
                &mut grid,
                corner,
                box_width,
                &nodes[index],
                replay.columns,
                newest,
            );

            let Some(question) = &nodes[index].question else {
                below.extend([None, None]);
                continue;
            };
            below.extend([Some(index + 1), Some(question.right)]);
            if level + 1 < levels {
                let half = slot / 2;
                let (yes, no) = (i * slot + half / 2, i * slot + half + half / 2);
                let branches = &mut grid[top + BOX_HEIGHT];
                let line: String = std::iter::repeat_n('─', no - yes - 1).collect();
                write_text(branches, yes, &format!("┌{line}┐"), Some(BORDER));
                write_text(branches, middle(i), "┴", Some(BORDER));
                write_text(branches, (yes + middle(i)) / 2 - 1, "yes", None);
                write_text(branches, (no + middle(i)) / 2, "no", None);
            }
        }
        row = below;
    }
    grid.iter().map(|row| paint(row)).collect()
}

/// A line chart of the forest's accuracy after each finished tree, drawn with braille dots.
fn draw_chart(replay: &Replay, finished: usize, width: usize, height: usize) -> Vec<String> {
    // Round the axis outwards to steps of 5%, over all trees, so it never moves.
    let lowest = replay.together.iter().copied().fold(1.0, f64::min);
    let highest = replay.together.iter().copied().fold(0.0, f64::max);
    let bottom = (lowest * 20.0).floor() / 20.0;
    let top = ((highest * 20.0).ceil() / 20.0).max(bottom + 0.05);

    let plot_width = width - 6;
    let (dots_x, dots_y) = (plot_width * 2, height * 4);
    let last = replay.together.len() - 1;
    let mut cells = vec![vec![0u32; plot_width]; height];
    let mut previous = None;

    for x in 0..dots_x {
        let tree = (x * last + (dots_x - 1) / 2) / (dots_x - 1);
        if tree >= finished {
            break;
        }
        let share = (top - replay.together[tree]) / (top - bottom);
        let y = (share * (dots_y - 1) as f64).round() as usize;
        let before = previous.replace(y).unwrap_or(y);
        for y in y.min(before)..=y.max(before) {
            // Bit of each dot in a braille character, by row and then column.
            const DOTS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
            cells[y / 4][x / 2] |= DOTS[y % 4][x % 2];
        }
    }

    let mut lines: Vec<String> = cells
        .iter()
        .enumerate()
        .map(|(row, cells)| {
            let axis = match row {
                0 => format!("{:>3.0}% ", 100.0 * top),
                _ if row + 1 == height => format!("{:>3.0}% ", 100.0 * bottom),
                _ => " ".repeat(5),
            };
            let dots: String = cells
                .iter()
                .map(|bits| char::from_u32(0x2800 + bits).unwrap_or(' '))
                .collect();
            format!("{}{dots}", dim(&format!("{axis}│")))
        })
        .collect();

    let end = format!("{} trees", last + 1);
    lines.push(dim(&format!("      1{end:>0$}", plot_width - 1)));
    lines
}

fn draw(replay: &Replay, state: &State, (width, height): (usize, usize)) -> Vec<String> {
    const OTHER_LINES: usize = 8; // everything but the tree and the plot
    const MIN_PLOT: usize = 3;
    let min_height = OTHER_LINES + replay.levels + MIN_PLOT;
    if width < MIN_WIDTH || height < min_height {
        return vec![
            clip(&format!("Needs {MIN_WIDTH}x{min_height},"), width),
            clip(&format!("this is {width}x{height}."), width),
        ];
    }
    let lines_per_level = if height >= min_height + replay.levels {
        2
    } else {
        1
    };
    let plot_height = (height - OTHER_LINES - replay.levels * lines_per_level).min(8);

    let nodes = &replay.trees[state.tree];
    let status = if state.all_done(replay) {
        "done, space to replay"
    } else if state.paused {
        "paused"
    } else {
        "growing"
    };
    let title = format!(
        "Tree {} of {}   node {} of {}   speed {}/{}   {status}",
        state.tree + 1,
        replay.trees.len(),
        state.shown,
        nodes.len(),
        state.speed + 1,
        SPEEDS.len(),
    );
    let mut legend = String::new();
    for (class, (r, g, b)) in CLASSES.iter().zip(COLORS) {
        legend += &format!("\x1b[38;2;{r};{g};{b}m■\x1b[0m {class}   ");
    }

    if state.show_nodes {
        let mut lines = vec![bold(&clip(&title, width))];
        lines.push(legend + &dim("gini 0 = not mixed"));
        lines.push(dim(&describe_path(replay, state, width)));
        // Everything but the boxes: three lines above and the keys below.
        lines.extend(draw_nodes(replay, state, width, height - 4));
        lines.push(dim(&clip(NODE_KEYS, width)));
        return lines;
    }

    let (r, g, b) = MIXED;
    legend += &format!("\x1b[38;2;{r};{g};{b}m■\x1b[0m mixed   ");
    legend += &dim("wider = more eggs");
    let guide = "Bar = group of eggs, white = newest. Yes goes left, no right.";
    let mut lines = vec![bold(&clip(&title, width)), legend, dim(guide)];
    lines.extend(draw_tree(replay, state, width, lines_per_level));

    let newest = &nodes[state.shown - 1];
    let news = if state.tree_done(replay) {
        format!(
            "Tree finished: {:.1}% right on test eggs by itself",
            100.0 * replay.alone[state.tree]
        )
    } else if let Some(question) = &newest.question {
        format!(
            "{} ≤ {}?  yes: {} eggs, no: {}",
            replay.columns[question.feature],
            number(question.value),
            question.yes,
            newest.eggs() - question.yes
        )
    } else {
        format!(
            "Leaf: {} eggs, answers {}",
            newest.eggs(),
            CLASSES[majority(&newest.counts)]
        )
    };
    lines.push(clip(&news, width));
    lines.push(String::new());

    let finished = state.tree + usize::from(state.tree_done(replay));
    let forest = match finished {
        0 => "Forest accuracy on test eggs".to_string(),
        n => format!(
            "Forest accuracy on test eggs: {:.1}% with {n} {} voting",
            100.0 * replay.together[n - 1],
            if n == 1 { "tree" } else { "trees" }
        ),
    };
    lines.push(bold(&clip(&forest, width)));
    lines.extend(draw_chart(replay, finished, width, plot_height));
    lines.push(dim(&clip(MAP_KEYS, width)));
    lines
}

fn stty(args: &[&str]) -> io::Result<String> {
    let output = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other("stty failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Width and height of the terminal.
fn screen_size() -> Option<(usize, usize)> {
    let size = stty(&["size"]).ok()?;
    let (height, width) = size.split_once(' ')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

/// Takes over the terminal, and gives it back when dropped, even after a panic.
struct Screen {
    settings: String,
}

impl Screen {
    fn open() -> io::Result<Self> {
        let screen = Screen {
            settings: stty(&["-g"])?,
        };
        // Pass on every key at once, without showing it.
        stty(&["-icanon", "-echo", "-isig", "min", "1"])?;
        // Second screen, no cursor, no line wrapping.
        print!("\x1b[?1049h\x1b[?25l\x1b[?7l");
        io::stdout().flush()?;
        Ok(screen)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = write!(out, "\x1b[0m\x1b[?7h\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
        let _ = stty(&[&self.settings]);
    }
}

pub fn watch(
    forest: &RandomForest,
    columns: &[String],
    test: &[Row],
) -> Result<(), Box<dyn Error>> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("watch needs a terminal".into());
    }
    let replay = Replay::new(forest, columns, test);
    let mut state = State::start(2, false);

    let _screen = Screen::open()?;
    let (sender, keys) = mpsc::channel();
    thread::spawn(move || {
        let mut buffer = [0; 64];
        while let Ok(length @ 1..) = io::stdin().read(&mut buffer) {
            for key in parse_keys(&buffer[..length]) {
                if sender.send(key).is_err() {
                    return;
                }
            }
        }
    });

    let mut size = screen_size().unwrap_or((80, 24));
    let mut size_checked = Instant::now();
    let mut drawn = Vec::new();
    let mut next_step = Instant::now() + Duration::from_millis(SPEEDS[state.speed]);
    loop {
        if size_checked.elapsed() > Duration::from_millis(300) {
            let new_size = screen_size().unwrap_or(size);
            if new_size != size {
                print!("\x1b[2J"); // remove what the old size left behind
                size = new_size;
                drawn.clear();
            }
            size_checked = Instant::now();
        }

        let lines = draw(&replay, &state, size);
        if lines != drawn {
            // Clear each line before writing it: clearing after a full line would eat its last
            // column. The ?2026 codes ask the terminal to show the frame all at once.
            // A shorter frame, such as after switching views, needs an empty screen.
            let clear = if lines.len() < drawn.len() {
                "\x1b[2J"
            } else {
                ""
            };
            let frame = format!(
                "\x1b[?2026h{clear}\x1b[H\x1b[K{}\x1b[?2026l",
                lines.join("\r\n\x1b[K")
            );
            let mut out = io::stdout().lock();
            out.write_all(frame.as_bytes())?;
            out.flush()?;
            drawn = lines;
        }

        match keys.recv_timeout(next_step.saturating_duration_since(Instant::now())) {
            Ok(key) => {
                if !state.press(key, &replay) {
                    return Ok(());
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if !state.paused {
                    state.advance(&replay);
                }
                next_step = Instant::now() + Duration::from_millis(SPEEDS[state.speed]);
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_arrow_keys_are_arrows() {
        assert_eq!(parse_keys(b"\x1b[C\x1bOD"), [Key::Right, Key::Left]);
        assert_eq!(parse_keys(b"C"), [Key::Char(b'C')]);
        assert_eq!(parse_keys(b"\x1b[5~q"), [Key::Char(b'q')]);
    }

    #[test]
    fn children_are_found_from_their_parent() {
        let leaf = |thriving| {
            Box::new(Node::Leaf {
                counts: [thriving, 0, 0],
            })
        };
        let split = |counts, left, right| Node::Internal {
            counts,
            feature: 0,
            value: 1.0,
            left,
            right,
        };
        let inner = Box::new(split([5, 0, 0], leaf(2), leaf(3)));
        let mut nodes = Vec::new();
        place(&split([9, 0, 0], inner, leaf(4)), 0, 0, &mut nodes);

        let right = |i: usize| nodes[i].question.as_ref().map(|question| question.right);
        assert_eq!(nodes[right(0).unwrap()].counts, [4, 0, 0]);
        assert_eq!(nodes[right(1).unwrap()].counts, [3, 0, 0]);
        assert!(right(2).is_none());
    }
}
