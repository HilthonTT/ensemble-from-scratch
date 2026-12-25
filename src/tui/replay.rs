//! The forest, laid out so that its growth can be replayed.

use crate::{
    data::Row,
    forest::RandomForest,
    metrics,
    tree::{Counts, Node, majority},
};

/// A node placed on screen: its level, and where its eggs sit in a row of all the tree's eggs.
pub struct Placed {
    pub depth: usize,
    pub start: usize,
    pub counts: Counts,
    pub question: Option<Question>,
}

pub struct Question {
    pub feature: usize,
    pub value: f64,
    /// Eggs that answer yes and go left.
    pub yes: usize,
    /// Where the right child is in the list. The left child always comes right after its parent.
    pub right: usize,
}

impl Placed {
    pub fn eggs(&self) -> usize {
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
pub struct Replay<'a> {
    pub columns: &'a [String],
    pub trees: Vec<Vec<Placed>>,
    /// The test eggs, and how many trees voted for each class.
    pub eggs: &'a [Row],
    pub votes: Vec<Counts>,
    pub levels: usize,
    /// Test accuracy of each tree on its own.
    pub alone: Vec<f64>,
    /// Test accuracy of the vote between the first tree up to each tree.
    pub together: Vec<f64>,
}

impl<'a> Replay<'a> {
    pub fn new(forest: &RandomForest, columns: &'a [String], eggs: &'a [Row]) -> Self {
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

        let mut votes = vec![Counts::default(); eggs.len()];
        let together = forest
            .trees
            .iter()
            .map(|tree| {
                for (votes, (features, _)) in votes.iter_mut().zip(eggs) {
                    votes[tree.predict(features)] += 1;
                }
                let right = votes
                    .iter()
                    .zip(eggs)
                    .filter(|(votes, (_, label))| majority(votes) == *label)
                    .count();
                right as f64 / eggs.len() as f64
            })
            .collect();

        Replay {
            columns,
            levels: deepest.unwrap_or(0) + 1,
            alone: forest
                .trees
                .iter()
                .map(|tree| metrics::accuracy(eggs, |features| tree.predict(features)))
                .collect(),
            together,
            trees,
            eggs,
            votes,
        }
    }

    /// The nodes an egg passes through in a tree, from the root to its leaf.
    pub fn path_of(&self, egg: usize, tree: usize) -> Vec<usize> {
        let (features, _) = &self.eggs[egg];
        let mut path = vec![0];
        let mut node = 0;
        while let Some(question) = &self.trees[tree][node].question {
            node = if features[question.feature] <= question.value {
                node + 1
            } else {
                question.right
            };
            path.push(node);
        }
        path
    }

    /// A node's question in words, such as "Egg Tooth ≤ 6.5?".
    pub fn ask(&self, question: &Question) -> String {
        let name = &self.columns[question.feature];
        format!("{name} ≤ {}?", number(question.value))
    }
}

/// At most two decimals, and no zeros at the end.
pub fn number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn an_egg_ends_in_the_leaf_that_judges_it() {
        use crate::{rng::Rng, tree::Params};

        let eggs: Vec<Row> = (0..60)
            .map(|i| (vec![i as f64, (i % 7) as f64], i % 3))
            .collect();
        let params = Params {
            max_depth: 5,
            min_leaf: 2,
            max_features: 1,
        };
        let forest = RandomForest::fit(&eggs, 4, &params, &mut Rng::new(3));
        let columns = ["a", "b"].map(String::from);
        let replay = Replay::new(&forest, &columns, &eggs);

        for (egg, (features, _)) in eggs.iter().enumerate() {
            for (tree, grown) in forest.trees.iter().enumerate() {
                let leaf = replay.path_of(egg, tree).pop().unwrap();
                assert_eq!(&replay.trees[tree][leaf].counts, grown.leaf(features));
            }
        }
    }
}
