use crate::{
    data::{Row, Shares},
    logistic::expand,
};

/// Predicts an egg from the training eggs that look most like it.
pub struct NearestNeighbors {
    /// One over the variance of each column, so every column counts the same.
    scales: Vec<f64>,
    eggs: Vec<(Vec<f64>, usize)>,
    k: usize,
}

impl NearestNeighbors {
    pub fn fit(rows: &[Row], k: usize) -> Self {
        let eggs: Vec<Row> = rows
            .iter()
            .map(|(features, label)| (expand(features), *label))
            .collect();
        let count = eggs.len() as f64;
        let scales = (0..eggs[0].0.len())
            .map(|c| {
                let average = eggs.iter().map(|(egg, _)| egg[c]).sum::<f64>() / count;
                let squares = eggs.iter().map(|(egg, _)| (egg[c] - average).powi(2));
                1.0 / (squares.sum::<f64>() / count).max(1e-9)
            })
            .collect();
        NearestNeighbors { scales, eggs, k }
    }

    /// The class shares among the k nearest eggs. Only compares scores that are known.
    pub fn shares(&self, features: &[f64]) -> Shares {
        let egg = expand(features);
        let known: Vec<usize> = (0..egg.len()).filter(|&c| !egg[c].is_nan()).collect();
        let distance = |other: &[f64]| -> f64 {
            known
                .iter()
                .map(|&c| (egg[c] - other[c]).powi(2) * self.scales[c])
                .sum()
        };

        let mut near: Vec<(f64, usize)> = self
            .eggs
            .iter()
            .map(|(other, label)| (distance(other), *label))
            .collect();
        let k = self.k.min(near.len());
        near.select_nth_unstable_by(k - 1, |a, b| a.0.total_cmp(&b.0));

        let mut shares = Shares::default();
        for (_, label) in &near[..k] {
            shares[*label] += 1.0 / k as f64;
        }
        shares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_nearest_eggs_and_ignores_missing_scores() {
        let egg = |a: f64, b: f64| vec![a, b, 0.0, 0.0, 0.0, 0.0, 0.0];
        let rows: Vec<Row> = (0..20)
            .map(|i| (egg(i as f64, (i % 2) as f64), usize::from(i >= 10)))
            .collect();
        let model = NearestNeighbors::fit(&rows, 3);
        assert_eq!(model.shares(&egg(2.0, 0.0)), [1.0, 0.0, 0.0]);
        assert_eq!(model.shares(&egg(17.0, f64::NAN)), [0.0, 1.0, 0.0]);
    }
}
