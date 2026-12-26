//! The forest, and one tree from close by.

use crate::world::World;
use decision_simulator::{
    data::Row,
    tree::{Counts, Node, gini_impurity, majority},
};
use serde::Serialize;

/// Bars in the chart of a column without whole numbers.
const BINS: usize = 14;
/// Rows of nodes on the screen: the one at the top and two below it.
const LEVELS: usize = 3;
/// How far a crown opens to each side, in radians.
const OPEN: f64 = 1.0;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForestView {
    trees: Vec<Vec<Branch>>,
    /// Accuracy of each tree alone, and of the vote up to each tree.
    alone: Vec<f64>,
    together: Vec<f64>,
    out_of_bag: Vec<f64>,
    test_eggs: usize,
}

/// A line of a drawn tree, in a square from 0 to 1 with the trunk at the bottom.
#[derive(Serialize)]
pub struct Branch {
    from: (f64, f64),
    to: (f64, f64),
    /// Share of the tree's eggs that go through here.
    eggs: f64,
    depth: usize,
    /// The most common class, if this branch ends in a leaf.
    leaf: Option<usize>,
}

fn counts(node: &Node) -> &Counts {
    match node {
        Node::Leaf { counts } | Node::Internal { counts, .. } => counts,
    }
}

fn leaves(node: &Node) -> usize {
    match node {
        Node::Leaf { .. } => 1,
        Node::Internal { left, right, .. } => leaves(left) + leaves(right),
    }
}

/// Places a node and everything above it. Every leaf gets an equal part of the angles.
fn grow(node: &Node, from: (f64, f64), angles: (f64, f64), depth: usize, out: &mut Vec<Branch>) {
    let (low, high) = angles;
    let (sin, cos) = ((low + high) / 2.0).sin_cos();
    let length = 0.3 * 0.85_f64.powi(depth as i32);
    let to = (from.0 + length * sin, from.1 - length * cos);
    let eggs = counts(node).iter().sum::<usize>() as f64;
    let leaf = match node {
        Node::Leaf { counts } => Some(majority(counts)),
        Node::Internal { .. } => None,
    };
    out.push(Branch {
        from,
        to,
        eggs,
        depth,
        leaf,
    });
    if let Node::Internal { left, right, .. } = node {
        let middle = low + (high - low) * leaves(left) as f64 / leaves(node) as f64;
        grow(left, to, (low, middle), depth + 1, out);
        grow(right, to, (middle, high), depth + 1, out);
    }
}

fn draw(root: &Node) -> Vec<Branch> {
    let mut branches = Vec::new();
    grow(root, (0.0, 0.0), (-OPEN, OPEN), 0, &mut branches);

    let all = branches.iter().map(|branch| branch.to);
    let (left, right, top) = all.fold((0.0, 0.0, 0.0), |(l, r, t): (f64, f64, f64), (x, y)| {
        (l.min(x), r.max(x), t.min(y))
    });
    let scale = 1.0 / (right - left).max(-top);
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    let place = |(x, y): (f64, f64)| {
        let x = 0.5 + (x - (left + right) / 2.0) * scale;
        (round(x), round(1.0 + y * scale))
    };
    let total = branches[0].eggs;
    for branch in &mut branches {
        branch.from = place(branch.from);
        branch.to = place(branch.to);
        branch.eggs = round(branch.eggs / total);
    }
    branches
}

pub fn view(world: &World) -> ForestView {
    let trees = world.forest.trees.iter();
    ForestView {
        trees: trees.map(|tree| draw(&tree.root)).collect(),
        alone: world.alone.clone(),
        together: world.together.clone(),
        out_of_bag: world.forest.out_of_bag.clone(),
        test_eggs: world.test.len(),
    }
}

/// The questions around one node, and how one test egg answers them.
#[derive(Serialize)]
pub struct TreeView {
    /// The questions and answers that lead to the node at the top.
    crumbs: Vec<Step>,
    /// Three rows with one, two and four places. A place is empty below a leaf.
    levels: Vec<Vec<Option<NodeView>>>,
    egg: TestEgg,
}

#[derive(Serialize)]
struct Step {
    question: String,
    yes: bool,
    /// The egg's own value for this question.
    value: String,
}

#[derive(Serialize)]
struct TestEgg {
    /// Every question it answers, from the root to its leaf.
    steps: Vec<Step>,
    leaf: usize,
    votes: Counts,
    answer: usize,
    really: usize,
}

#[derive(Serialize)]
struct NodeView {
    path: Vec<bool>,
    counts: Counts,
    /// The egg we follow comes through here.
    followed: bool,
    gini: f64,
    question: Option<Question>,
}

#[derive(Serialize)]
struct Question {
    text: String,
    bins: Vec<Counts>,
    /// Where the split is, from 0 at the left to 1 at the right.
    split: f64,
    low: String,
    high: String,
    /// Where the followed egg is.
    egg: Option<f64>,
}

pub fn number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn step(world: &World, egg: &[f64], feature: usize, value: f64, yes: bool) -> Step {
    Step {
        question: question(world, feature, value),
        yes,
        value: number(egg[feature]),
    }
}

fn question(world: &World, feature: usize, value: f64) -> String {
    format!("{} ≤ {}", world.columns[feature], number(value))
}

/// A node with the training eggs that reach it.
struct Seen<'a> {
    node: &'a Node,
    eggs: Vec<&'a Row>,
    path: Vec<bool>,
}

impl<'a> Seen<'a> {
    fn child(&self, yes: bool) -> Option<Seen<'a>> {
        let Node::Internal {
            feature,
            value,
            left,
            right,
            ..
        } = self.node
        else {
            return None;
        };
        let eggs = self.eggs.iter().copied();
        Some(Seen {
            node: if yes { left } else { right },
            eggs: eggs
                .filter(|(egg, _)| (egg[*feature] <= *value) == yes)
                .collect(),
            path: [self.path.as_slice(), &[yes]].concat(),
        })
    }

    fn view(&self, world: &World, egg: &[f64], way: &[bool]) -> NodeView {
        let mut classes = Counts::default();
        for (_, label) in &self.eggs {
            classes[*label] += 1;
        }
        let followed = way.starts_with(&self.path);
        let question = match self.node {
            Node::Leaf { .. } => None,
            Node::Internal { feature, value, .. } => {
                let egg = followed.then(|| egg[*feature]);
                Some(self.question(world, *feature, *value, egg))
            }
        };
        NodeView {
            path: self.path.clone(),
            // A leaf answers with the eggs its tree learned from, so show those.
            counts: if question.is_some() {
                classes
            } else {
                *counts(self.node)
            },
            followed,
            gini: gini_impurity(counts(self.node)),
            question,
        }
    }

    /// How the eggs here are spread over the column that is asked about.
    fn question(&self, world: &World, feature: usize, split: f64, egg: Option<f64>) -> Question {
        let values = self.eggs.iter().map(|(egg, _)| egg[feature]).chain(egg);
        let (low, high) = values.fold((split, split), |(l, h), v| (l.min(v), h.max(v)));
        // Whole numbers get a bar each, so none share one by accident.
        let whole = self.eggs.iter().all(|(egg, _)| egg[feature].fract() == 0.0);
        let (first, last) = (low.floor(), high.ceil());
        let (from, to, count) = if whole {
            (first - 0.5, last + 0.5, (last - first) as usize + 1)
        } else {
            (low, high, BINS)
        };
        let part = |value: f64| ((value - from) / (to - from).max(1e-9)).clamp(0.0, 1.0);

        let mut bins = vec![Counts::default(); count];
        for (egg, label) in &self.eggs {
            let bin = (part(egg[feature]) * count as f64) as usize;
            bins[bin.min(count - 1)][*label] += 1;
        }
        Question {
            text: question(world, feature, split),
            bins,
            split: part(split),
            low: number(if whole { first } else { low }),
            high: number(if whole { last } else { high }),
            egg: egg.map(part),
        }
    }
}

/// None if there is no such tree or egg.
pub fn tree(world: &World, tree: usize, path: &[bool], egg: usize) -> Option<TreeView> {
    let root = &world.forest.trees.get(tree)?.root;
    let (egg, really) = world.test.get(egg)?;

    let mut steps = Vec::new();
    let mut node = root;
    while let Node::Internal {
        feature,
        value,
        left,
        right,
        ..
    } = node
    {
        let yes = egg[*feature] <= *value;
        steps.push(step(world, egg, *feature, *value, yes));
        node = if yes { left } else { right };
    }
    let way: Vec<bool> = steps.iter().map(|step| step.yes).collect();

    let mut top = Seen {
        node: root,
        eggs: world.train.iter().collect(),
        path: Vec::new(),
    };
    let mut crumbs = Vec::new();
    for &yes in path {
        let Node::Internal { feature, value, .. } = top.node else {
            break;
        };
        crumbs.push(step(world, egg, *feature, *value, yes));
        top = top.child(yes)?;
    }

    let mut levels = Vec::new();
    let mut row = vec![Some(top)];
    for _ in 0..LEVELS {
        let views = row.iter().map(|seen| {
            let seen = seen.as_ref()?;
            Some(seen.view(world, egg, &way))
        });
        levels.push(views.collect());
        row = row
            .iter()
            .flat_map(|seen| [true, false].map(|yes| seen.as_ref()?.child(yes)))
            .collect();
    }

    Some(TreeView {
        crumbs,
        levels,
        egg: TestEgg {
            steps,
            leaf: majority(counts(node)),
            votes: world.forest.votes(egg),
            answer: world.forest.predict(egg),
            really: *really,
        },
    })
}
