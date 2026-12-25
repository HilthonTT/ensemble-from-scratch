use crate::{data::Row, rng::Rng, tree::Counts};

/// Share of rows where the prediction matches the real outcome.
pub fn accuracy(rows: &[Row], predict: impl Fn(&[f64]) -> usize) -> f64 {
    let right = rows
        .iter()
        .filter(|(features, label)| predict(features) == *label)
        .count();
    right as f64 / rows.len() as f64
}
