use crate::{
    data::{Row, Shares},
    rng::Rng,
    tree::{Counts, DecisionTree, Params, majority},
};

pub struct RandomForest {
    pub trees: Vec<DecisionTree>,
}

impl RandomForest {
    pub fn fit(rows: &[Row], num_trees: usize, params: &Params, rng: &mut Rng) -> Self {
        let trees = (0..num_trees)
            .map(|_| {
                // Draw as many eggs as there are, putting each one back after its draw.
                let sample: Vec<usize> = rows.iter().map(|_| rng.below(rows.len())).collect();
                DecisionTree::fit(rows, &sample, params, rng)
            })
            .collect();

        RandomForest { trees }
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

        assert_eq!(forest.predict(&[3.0, 0.0]), 0);
        assert_eq!(forest.predict(&[36.0, 0.0]), 1);
        assert_eq!(forest.votes(&[20.0, 1.0]).iter().sum::<usize>(), 25);
        let total: f64 = forest.shares(&[20.0, 1.0]).iter().sum();
        assert!((total - 1.0).abs() < 1e-9);
    }
}
