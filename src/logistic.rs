use crate::data::{CLASSES, Row, Shares};

const ROUNDS: usize = 600;
const STEP: f64 = 0.3;
/// Pulls weights towards zero, so no single column takes over.
const PENALTY: f64 = 0.002;
/// Every row ends with: shell pattern, nest bond, ember rate, lunar affinity, yolk glow.
const TRAITS: usize = 5;

pub struct LogisticRegression {
    averages: Vec<f64>,
    spreads: Vec<f64>,
    /// One weight per column for each class. The last one is the constant.
    weights: [Vec<f64>; CLASSES.len()],
}

impl LogisticRegression {
    pub fn fit(rows: &[Row]) -> Self {
        let eggs = rows.len() as f64;
        let expanded: Vec<Vec<f64>> = rows.iter().map(|(features, _)| expand(features)).collect();
        let columns = expanded[0].len();

        let average = |c: usize| expanded.iter().map(|row| row[c]).sum::<f64>() / eggs;
        let averages: Vec<f64> = (0..columns).map(average).collect();
        let spread = |c: usize| {
            let squares = expanded.iter().map(|row| (row[c] - averages[c]).powi(2));
            (squares.sum::<f64>() / eggs).sqrt().max(1e-9)
        };
        let spreads: Vec<f64> = (0..columns).map(spread).collect();

        let mut model = LogisticRegression {
            averages,
            spreads,
            weights: std::array::from_fn(|_| vec![0.0; columns + 1]),
        };
        let inputs: Vec<Vec<f64>> = rows
            .iter()
            .map(|(features, _)| model.scale(features))
            .collect();

        for _ in 0..ROUNDS {
            model.learn(&inputs, rows);
        }
        model
    }

    /// One round: see how wrong every egg is, then nudge all weights a little.
    fn learn(&mut self, inputs: &[Vec<f64>], rows: &[Row]) {
        let mut slopes = self.weights.clone();
        for slope in slopes.iter_mut().flatten() {
            *slope *= PENALTY;
        }

        for (input, (_, label)) in inputs.iter().zip(rows) {
            let shares = self.shares_of(input);
            for (class, slopes) in slopes.iter_mut().enumerate() {
                let wanted = if class == *label { 1.0 } else { 0.0 };
                let error = shares[class] - wanted;
                for (slope, value) in slopes.iter_mut().zip(input) {
                    *slope += error * value / rows.len() as f64;
                }
            }
        }

        for (weights, slopes) in self.weights.iter_mut().zip(&slopes) {
            for (weight, slope) in weights.iter_mut().zip(slopes) {
                *weight -= STEP * slope;
            }
        }
    }

    /// Puts every column on the same scale, then adds a 1 for the constant.
    fn scale(&self, features: &[f64]) -> Vec<f64> {
        let mut input: Vec<f64> = expand(features)
            .iter()
            .zip(self.averages.iter().zip(&self.spreads))
            .map(|(value, (average, spread))| (value - average) / spread)
            .collect();
        input.push(1.0);
        input
    }

    /// Adds up weight times value per class, then turns the totals into shares (softmax).
    fn shares_of(&self, input: &[f64]) -> Shares {
        let totals = self.weights.each_ref().map(|weights| {
            let parts = weights
                .iter()
                .zip(input)
                .map(|(weight, value)| weight * value);
            parts.sum::<f64>()
        });
        let highest = totals.iter().copied().fold(f64::MIN, f64::max);
        let powers = totals.map(|total| (total - highest).exp());
        let sum: f64 = powers.iter().sum();
        powers.map(|power| power / sum)
    }

    /// How likely each class is.
    pub fn shares(&self, features: &[f64]) -> Shares {
        self.shares_of(&self.scale(features))
    }
}

/// Turns shell pattern and yolk glow into yes/no columns, as their numbers have no order.
pub(crate) fn expand(features: &[f64]) -> Vec<f64> {
    let (scores, traits) = features.split_at(features.len() - TRAITS);
    let mut columns = [scores, &traits[1..4]].concat();
    for value in [traits[0], traits[4]] {
        columns.extend((0..4).map(|option| if value == option as f64 { 1.0 } else { 0.0 }));
    }
    columns
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::data::most_likely;

    /// One score, then the five traits. Only the score and the shell pattern vary.
    fn egg(score: usize, shell: usize) -> Vec<f64> {
        vec![score as f64, shell as f64, 0.0, 0.0, 0.0, 0.0]
    }

    #[test]
    fn learns_that_a_high_score_matters() {
        let rows: Vec<Row> = (1..=10)
            .map(|score| (egg(score, score % 4), usize::from(score > 5)))
            .collect();
        let model = LogisticRegression::fit(&rows);

        assert_eq!(most_likely(&model.shares(&egg(1, 1))), 0);
        assert_eq!(most_likely(&model.shares(&egg(10, 1))), 1);
        let total: f64 = model.shares(&egg(5, 0)).iter().sum();
        assert!((total - 1.0).abs() < 1e-9);
    }

    #[test]
    fn shell_patterns_have_no_order() {
        // Patterns 0 and 2 against 1 and 3: impossible to learn from the number itself.
        let rows: Vec<Row> = (0..40).map(|i| (egg(5, i % 4), i % 2)).collect();
        let model = LogisticRegression::fit(&rows);
        for shell in 0..4 {
            assert_eq!(most_likely(&model.shares(&egg(5, shell))), shell % 2);
        }
    }
}
