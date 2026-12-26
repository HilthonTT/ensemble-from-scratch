use crate::{
    data::{self, CLASSES, Hatchery, Row, Shares, most_likely},
    ensemble::Ensemble,
    metrics,
    rng::Rng,
    tree::Params,
};

/// Parts to divide the eggs into. Each part is predicted by models trained on the others.
const FOLDS: usize = 5;
/// How often to start over with the eggs in another order.
const REPEATS: usize = 3;
const ROUNDS: usize = FOLDS * REPEATS;
/// Upper ends of the groups in the check of the shares.
const SHARE_GROUPS: [f64; 6] = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0];

/// The accuracy in every round, with every score known and with scores missing.
struct Scores {
    name: &'static str,
    complete: Vec<f64>,
    gaps: Vec<f64>,
}

impl Scores {
    fn new(name: &'static str) -> Self {
        Scores {
            name,
            complete: Vec::new(),
            gaps: Vec::new(),
        }
    }

    fn add(&mut self, complete: &[Row], gaps: &[Row], predict: impl Fn(&[f64]) -> usize) {
        self.complete.push(metrics::accuracy(complete, &predict));
        self.gaps.push(metrics::accuracy(gaps, &predict));
    }
}

/// Predictions with about the same share, to see if they are right as often as they say.
#[derive(Default, Clone, Copy)]
struct ShareGroup {
    eggs: usize,
    right: usize,
    total_share: f64,
}

/// Splits the rows into the ones to train on and part `fold` to test on.
fn fold_of(rows: &[Row], fold: usize) -> (Vec<Row>, Vec<Row>) {
    let (test, train): (Vec<_>, Vec<_>) = rows
        .iter()
        .cloned()
        .enumerate()
        .partition(|(i, _)| i % FOLDS == fold);
    let rows_of = |part: Vec<(usize, Row)>| part.into_iter().map(|(_, row)| row).collect();
    (rows_of(train), rows_of(test))
}

fn average(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// How far the rounds typically are from their average.
fn spread(values: &[f64]) -> f64 {
    let middle = average(values);
    let squares: f64 = values.iter().map(|value| (value - middle).powi(2)).sum();
    (squares / (values.len() - 1) as f64).sqrt()
}

/// Tells `progress` how many of the rounds are done.
pub fn run(hatchery: &Hatchery, num_trees: usize, params: &Params, progress: fn(usize, usize)) {
    println!("{ROUNDS} rounds: {REPEATS} times {FOLDS}-fold cross-validation. Takes a moment.\n");

    let mut always = Scores::new("Always Thriving");
    let mut forest = Scores::new("Forest alone");
    let mut logistic = Scores::new("Logistic regression alone");
    let mut both = Scores::new("Both together");
    let mut groups = [ShareGroup::default(); SHARE_GROUPS.len()];

    for repeat in 0..REPEATS {
        let mut rng = Rng::new(100 + repeat as u32);
        let mut rows = hatchery.hatched.clone();
        rng.shuffle(&mut rows);
        let mut examples = hatchery.incubating.clone();
        rng.shuffle(&mut examples);

        for fold in 0..FOLDS {
            progress(repeat * FOLDS + fold, ROUNDS);
            let (train, test) = fold_of(&rows, fold);
            let gaps = data::with_gaps(&test, &examples);
            let model = Ensemble::fit(&train, num_trees, params, &mut rng);

            always.add(&test, &gaps, |_| 0);
            forest.add(&test, &gaps, |egg| most_likely(&model.opinions(egg)[0]));
            logistic.add(&test, &gaps, |egg| most_likely(&model.opinions(egg)[1]));
            both.add(&test, &gaps, |egg| model.predict(egg));

            for (features, label) in &gaps {
                add_to_groups(&mut groups, &model.shares(features), *label);
            }
        }
    }

    progress(ROUNDS, ROUNDS);

    println!(
        "{:<27}{:>14}{:>18}",
        "Accuracy", "every score", "scores missing"
    );
    for scores in [&always, &forest, &logistic, &both] {
        println!(
            "{:<27}{:>7.1}% ±{:>4.1}{:>11.1}% ±{:>4.1}",
            scores.name,
            100.0 * average(&scores.complete),
            100.0 * spread(&scores.complete),
            100.0 * average(&scores.gaps),
            100.0 * spread(&scores.gaps),
        );
    }
    println!("± is how much one round typically differs from the average.\n");

    for other in [&forest, &logistic] {
        let wins = both.gaps.iter().zip(&other.gaps).filter(|(a, b)| a > b);
        let losses = both.gaps.iter().zip(&other.gaps).filter(|(a, b)| a < b);
        println!(
            "With scores missing, both together beat {} in {} rounds and lost in {}.",
            other.name.to_lowercase(),
            wins.count(),
            losses.count()
        );
    }

    println!("\nCan SharePercent be trusted? (scores missing)");
    println!(
        "{:<14}{:>12}{:>14}{:>10}",
        "Share", "predictions", "average share", "right"
    );
    let mut low = 1.0 / CLASSES.len() as f64;
    for (group, high) in groups.iter().zip(SHARE_GROUPS) {
        if group.eggs > 0 {
            println!(
                "{:<14}{:>12}{:>13.0}%{:>9.0}%",
                format!("{:.0} to {:.0}%", 100.0 * low, 100.0 * high),
                group.eggs,
                100.0 * group.total_share / group.eggs as f64,
                100.0 * group.right as f64 / group.eggs as f64,
            );
        }
        low = high;
    }
}

fn add_to_groups(groups: &mut [ShareGroup], shares: &Shares, label: usize) {
    let class = most_likely(shares);
    let share = shares[class];
    let last = groups.len() - 1;
    let index = SHARE_GROUPS.iter().position(|&high| share <= high);
    let group = &mut groups[index.unwrap_or(last)];
    group.eggs += 1;
    group.right += usize::from(class == label);
    group.total_share += share;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_egg_is_tested_once_and_never_trained_on() {
        let rows: Vec<Row> = (0..23).map(|i| (vec![i as f64], 0)).collect();
        let mut tested = Vec::new();
        for fold in 0..FOLDS {
            let (train, test) = fold_of(&rows, fold);
            assert_eq!(train.len() + test.len(), rows.len());
            assert!(test.iter().all(|row| !train.contains(row)));
            tested.extend(test.iter().map(|(features, _)| features[0] as usize));
        }
        tested.sort();
        assert_eq!(tested, (0..23).collect::<Vec<_>>());
    }

    #[test]
    fn a_share_lands_in_its_group() {
        let mut groups = [ShareGroup::default(); SHARE_GROUPS.len()];
        add_to_groups(&mut groups, &[0.75, 0.15, 0.10], 0);
        add_to_groups(&mut groups, &[0.72, 0.18, 0.10], 1);
        assert_eq!((groups[3].eggs, groups[3].right), (2, 1));
    }
}
