use crate::{data::Row, rng::Rng, tree::Counts};

/// Share of rows where the prediction matches the real outcome.
pub fn accuracy(rows: &[Row], predict: impl Fn(&[f64]) -> usize) -> f64 {
    let right = rows
        .iter()
        .filter(|(features, label)| predict(features) == *label)
        .count();
    right as f64 / rows.len() as f64
}

/// `table[actual][predicted]` counts eggs.
pub fn confusion(rows: &[Row], predict: impl Fn(&[f64]) -> usize) -> [Counts; 3] {
    let mut table = [Counts::default(); 3];

    for (features, label) in rows {
        table[*label][predict(features)] += 1;
    }

    table
}

/// Accuracy lost when one column is shuffled between eggs.
pub fn importance(
    rows: &[Row],
    column: usize,
    predict: impl Fn(&[f64]) -> usize,
    rng: &mut Rng,
) -> f64 {
    let mut values: Vec<f64> = rows.iter().map(|(features, _)| features[column]).collect();
    rng.shuffle(&mut values);

    let mut shuffled = rows.to_vec();
    for ((features, _), value) in shuffled.iter_mut().zip(values) {
        features[column] = value;
    }
    accuracy(rows, &predict) - accuracy(&shuffled, &predict)
}
