use crate::{
    data::{Row, Shares},
    rng::Rng,
    tree::{Counts, DecisionTree, Params, majority},
};

pub struct RandomForest {
    pub trees: Vec<DecisionTree>,
    /// Accuracy after each tree, judging every egg only by trees that did not learn from it.
    pub out_of_bag: Vec<f64>,
}

impl RandomForest {
    pub fn fit(rows: &[Row], num_trees: usize, params: &Params, rng: &mut Rng) -> Self {
        let mut votes = vec![Counts::default(); rows.len()];
        let mut out_of_bag = Vec::new();
        let trees = (0..num_trees)
            .map(|_| {
                // Draw as many eggs as there are, putting each one back after its draw.
                let sample: Vec<usize> = rows.iter().map(|_| rng.below(rows.len())).collect();
                let tree = DecisionTree::fit(rows, &sample, params, rng);
                out_of_bag.push(vote_unseen(&tree, rows, &sample, &mut votes));
                tree
            })
            .collect();

        RandomForest { trees, out_of_bag }
    }

    /// How likely each class is: the class shares of the leaves, averaged over all trees.
    pub fn shares(&self, features: &[f64]) -> Shares {
        let mut shares = Shares::default();

        for tree in &self.trees {
            let counts = tree.leaf(features);
            let eggs: usize = counts.iter().sum();
            for (share, count) in shares.iter_mut().zip(counts) {
                *share += *count as f64 / (eggs * self.trees.len()) as f64;
            }
        }

        shares
    }

    /// How many trees voted for each class.
    pub fn votes(&self, features: &[f64]) -> Counts {
        let mut votes = Counts::default();

        for tree in &self.trees {
            votes[tree.predict(features)] += 1;
        }

        votes
    }

    pub fn predict(&self, features: &[f64]) -> usize {
        majority(&self.votes(features))
    }
}

/// Lets a new tree vote on the eggs outside its sample, and returns the accuracy so far.
fn vote_unseen(tree: &DecisionTree, rows: &[Row], sample: &[usize], votes: &mut [Counts]) -> f64 {
    let mut seen = vec![false; rows.len()];
    for &i in sample {
        seen[i] = true;
    }
    let (mut judged, mut right) = (0, 0);
    for (((features, label), votes), seen) in rows.iter().zip(votes).zip(seen) {
        if !seen {
            votes[tree.predict(features)] += 1;
        }
        if votes.iter().any(|&count| count > 0) {
            judged += 1;
            right += usize::from(majority(votes) == *label);
        }
    }
    right as f64 / f64::from(judged.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_a_simple_rule_and_counts_every_vote() {
        let rows: Vec<Row> = (0..40)
            .map(|i| (vec![i as f64, (i % 3) as f64], usize::from(i >= 20)))
            .collect();
        let params = Params {
            max_depth: 3,
            min_leaf: 1,
            max_features: 2,
        };
        let forest = RandomForest::fit(&rows, 25, &params, &mut Rng::new(1));

        assert_eq!(forest.out_of_bag.len(), 25);
        assert!(forest.out_of_bag[24] > 0.9);
        assert_eq!(forest.predict(&[3.0, 0.0]), 0);
        assert_eq!(forest.predict(&[36.0, 0.0]), 1);
        assert_eq!(forest.votes(&[20.0, 1.0]).iter().sum::<usize>(), 25);
        let total: f64 = forest.shares(&[20.0, 1.0]).iter().sum();
        assert!((total - 1.0).abs() < 1e-9);
    }
}
