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
