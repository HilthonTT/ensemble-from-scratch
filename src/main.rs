mod data;
mod rng;

use std::{collections::HashMap, error::Error};

use crate::rng::Rng;

#[derive(Debug, Clone)]
enum Node {
    Internal {
        feature: usize,
        value: f64,
        left: Box<Node>,
        right: Box<Node>,
    },
    Leaf {
        label: usize,
    },
}

#[derive(Debug, Clone)]
struct DecisionTree {
    root: Node,
}

impl DecisionTree {
    // Method to predict the label for a given data point
    fn predict(&self, features: &[f64]) -> usize {
        Self::predict_node(&self.root, features)
    }

    // Recursive function to traverse the tree and make a prediction
    fn predict_node(node: &Node, features: &[f64]) -> usize {
        match node {
            Node::Internal {
                feature,
                value,
                left,
                right,
            } => {
                if features[*feature] <= *value {
                    Self::predict_node(left, features)
                } else {
                    Self::predict_node(right, features)
                }
            }
            Node::Leaf { label } => *label,
        }
    }
}

type Dataset = Vec<(Vec<f64>, usize)>;

fn gini_impurity(labels: &[usize]) -> f64 {
    let total = labels.len() as f64;
    let mut counts = HashMap::new();

    for &label in labels {
        *counts.entry(label).or_insert(0) += 1;
    }

    let impurity = counts
        .values()
        .map(|&count| {
            let prob = count as f64 / total;
            prob * (1.0 - prob)
        })
        .sum();

    impurity
}

fn best_split(dataset: &Dataset) -> (usize, f64, f64) {
    let mut best_feature = 0;
    let mut best_value = 0.0;
    let mut best_gini = f64::MAX;

    let num_features = dataset[0].0.len();

    for feature in 0..num_features {
        let mut values: Vec<f64> = dataset
            .iter()
            .map(|(features, _)| features[feature])
            .collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        values.dedup();

        for &value in &values {
            let (left, right): (Vec<_>, Vec<_>) = dataset
                .iter()
                .partition(|(features, _)| features[feature] <= value);

            let left_labels: Vec<_> = left.iter().map(|(_, label)| *label).collect();
            let right_labels: Vec<_> = right.iter().map(|(_, label)| *label).collect();

            let left_impurity = gini_impurity(&left_labels);
            let right_impurity = gini_impurity(&right_labels);

            let left_weight = left.len() as f64 / dataset.len() as f64;
            let right_weight = right.len() as f64 / dataset.len() as f64;

            let weighted_impurity = left_weight * left_impurity + right_weight * right_impurity;

            if weighted_impurity < best_gini {
                best_gini = weighted_impurity;
                best_feature = feature;
                best_value = value;
            }
        }
    }

    (best_feature, best_value, best_gini)
}

impl DecisionTree {
    // Recursive function to build the tree
    fn build_tree(dataset: &Dataset, max_depth: usize, depth: usize) -> Node {
        if dataset.is_empty() {
            return Node::Leaf { label: 0 }; // Default label
        }

        let labels: Vec<_> = dataset.iter().map(|(_, label)| *label).collect();
        let unique_labels: std::collections::HashSet<_> = labels.iter().cloned().collect();

        if unique_labels.len() == 1 {
            return Node::Leaf {
                label: *unique_labels.iter().next().unwrap(),
            };
        }

        if depth >= max_depth {
            let majority_label = labels
                .iter()
                .copied()
                .max_by_key(|&label| labels.iter().filter(|&&l| l == label).count())
                .unwrap();
            return Node::Leaf {
                label: majority_label,
            };
        }

        let (feature, value, _) = best_split(dataset);
        let (left, right): (Vec<_>, Vec<_>) = dataset
            .iter()
            .cloned()
            .partition(|(features, _)| features[feature] <= value);

        Node::Internal {
            feature,
            value,
            left: Box::new(Self::build_tree(&left, max_depth, depth + 1)),
            right: Box::new(Self::build_tree(&right, max_depth, depth + 1)),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // let dataset = vec![
    //     (vec![1.0, 2.0], 0),
    //     (vec![1.5, 1.5], 0),
    //     (vec![2.0, 2.5], 1),
    //     (vec![2.5, 1.0], 1),
    // ];

    // let tree = DecisionTree {
    //     root: DecisionTree::build_tree(&dataset, 2, 0),
    // };

    // println!("Prediction: {:}", tree.predict(&[1.0, 2.0]));
    // println!("Prediction: {:}", tree.predict(&[2.0, 2.5]));

    let hatchery = data::load("data/dragons")?;
    let (train, test) = data::split(hatchery.hatched, &mut Rng::new(42));

    train.iter().for_each(|(_, b)| println!("b: {}", b));
    test.iter().for_each(|(_, b)| println!("b: {}", b));

    Ok(())
}
