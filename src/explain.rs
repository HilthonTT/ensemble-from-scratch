//! Finds out which numbers of an egg made a model say what it says.

use crate::{
    data::{Row, Shares},
    rng::Rng,
};

pub struct Explanation {
    /// What the model says about the other eggs, on average.
    pub usual: Shares,
    /// Per known column: how much this egg's value moved the shares.
    /// Together they lead from `usual` to what the model says about this egg.
    pub effects: Vec<(usize, Shares)>,
}

/// Turns other eggs into this one, a value at a time in random order, and sees
/// how the shares move (Shapley values). Works for any model.
/// Missing scores are NaN, and stay missing in the other eggs too.
pub fn explain(
    egg: &[f64],
    others: &[Row],
    rng: &mut Rng,
    shares: impl Fn(&[f64]) -> Shares,
) -> Explanation {
    let mut usual = Shares::default();
    let mut effects = vec![Shares::default(); egg.len()];
    let mut order: Vec<usize> = (0..egg.len()).filter(|&c| !egg[c].is_nan()).collect();
    // Every egg is used in two opposite orders.
    let part = 1.0 / (2 * others.len()) as f64;

    for (other, _) in others {
        rng.shuffle(&mut order);
        for _ in 0..2 {
            let mut mixed = vec![f64::NAN; egg.len()];
            for &column in &order {
                mixed[column] = other[column];
            }
            let mut before = shares(&mixed);
            add(&mut usual, &before, part);
            for &column in &order {
                if mixed[column] == egg[column] {
                    continue;
                }
                mixed[column] = egg[column];
                let after = shares(&mixed);
                add(&mut effects[column], &after, part);
                add(&mut effects[column], &before, -part);
                before = after;
            }
            order.reverse();
        }
    }

    order.sort_unstable();
    Explanation {
        usual,
        effects: order.into_iter().map(|c| (c, effects[c])).collect(),
    }
}

fn add(total: &mut Shares, shares: &Shares, part: f64) {
    for (total, share) in total.iter_mut().zip(shares) {
        *total += part * share;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the first two columns count, and the first one twice as much.
    fn model(egg: &[f64]) -> Shares {
        let share = (2.0 * egg[0] + egg[1]) / 30.0;
        [1.0 - share, share, 0.0]
    }

    fn others() -> Vec<Row> {
        let egg = |i: usize| vec![(i % 5) as f64, (i % 3) as f64, (i % 7) as f64, 1.0];
        (0..105).map(|i| (egg(i), 0)).collect()
    }

    #[test]
    fn finds_the_columns_that_count() {
        let egg = [10.0, 10.0, 10.0, f64::NAN];
        let explanation = explain(&egg, &others(), &mut Rng::new(1), model);

        // The other eggs have 2 and 1 on average in the first two columns.
        let effect = |i: usize| explanation.effects[i].1[1];
        assert!((effect(0) - 2.0 * 8.0 / 30.0).abs() < 1e-9);
        assert!((effect(1) - 9.0 / 30.0).abs() < 1e-9);
        assert!(effect(2).abs() < 1e-9);
        assert_eq!(explanation.effects.len(), 3); // the missing one moves nothing
    }

    #[test]
    fn the_effects_add_up() {
        // Here the columns only count together.
        let model = |egg: &[f64]| {
            let share = egg[0] * egg[1] / 100.0;
            [1.0 - share, share, 0.0]
        };
        let egg = [7.0, 9.0, 3.0, 1.0];
        let explanation = explain(&egg, &others(), &mut Rng::new(1), model);
        for class in 0..3 {
            let moved: f64 = explanation.effects.iter().map(|(_, e)| e[class]).sum();
            assert!((explanation.usual[class] + moved - model(&egg)[class]).abs() < 1e-9);
        }
    }
}
