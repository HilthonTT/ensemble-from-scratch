mod simulate;
mod tui;

use data::CLASSES;
use ensemble::Ensemble;
use forest::RandomForest;
use prediction_simulator::{data, ensemble, evaluate, forest, metrics, rng, tree};
use rng::Rng;
use std::{env, error::Error, fs};
use tree::Params;

const TREES: usize = 100;

fn main() -> Result<(), Box<dyn Error>> {
    let command = env::args().nth(1).unwrap_or_default();
    if !["", "watch", "evaluate", "simulate"].contains(&command.as_str()) {
        return Err(
            format!("unknown command '{command}', try 'watch', 'evaluate' or 'simulate'").into(),
        );
    }

    let hatchery = data::load("data/dragons")?;
    let params = Params {
        max_depth: 8,
        min_leaf: 3,
        max_features: 5,
    };
    if command == "evaluate" {
        evaluate::run(&hatchery, TREES, &params);
        return Ok(());
    }
    if command == "simulate" {
        simulate::run(&hatchery, TREES, &params);
        return Ok(());
    }

    let (train, test) = data::split(hatchery.hatched.clone(), &mut Rng::new(42));
    let mut rng = Rng::new(7);
    let forest = RandomForest::fit(&train, TREES, &params, &mut rng);

    if command == "watch" {
        return tui::watch(&forest, &hatchery.columns, &test);
    }

    let model = Ensemble::fit(&train, TREES, &params, &mut rng);
    let predict = |features: &[f64]| model.predict(features);
    let test_with_gaps = data::with_gaps(&test, &hatchery.incubating);

    println!("Accuracy on test eggs");
    for (name, accuracy) in [
        (
            "Forest alone",
            metrics::accuracy(&test, |f| forest.predict(f)),
        ),
        (
            "With logistic regression",
            metrics::accuracy(&test, predict),
        ),
        (
            "Same, scores missing",
            metrics::accuracy(&test_with_gaps, predict),
        ),
    ] {
        println!("{name:<26}{:>5.1}%", 100.0 * accuracy);
    }

    println!(
        "\n{:<16}{:>10}{:>10}{:>10}",
        "really, called", CLASSES[0], CLASSES[1], CLASSES[2]
    );
    for (name, row) in CLASSES.iter().zip(metrics::confusion(&test, predict)) {
        println!("{name:<16}{:>10}{:>10}{:>10}", row[0], row[1], row[2]);
    }

    let mut ranked: Vec<(&String, f64)> = hatchery
        .columns
        .iter()
        .enumerate()
        .map(|(i, name)| (name, metrics::importance(&test, i, predict, &mut rng)))
        .collect();

    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("\nAccuracy lost without each column, top 5");
    for (name, lost) in &ranked[..5] {
        println!("{name:<20}{:>5.1} points", 100.0 * lost);
    }

    // The test is done, so the real predictions can learn from all hatched eggs.
    let model = Ensemble::fit(&hatchery.hatched, TREES, &params, &mut rng);

    let mut csv = String::from("EggID,Prediction,SharePercent\n");
    for (id, features) in &hatchery.incubating {
        let class = model.predict(features);
        let share = 100.0 * model.shares(features)[class];
        csv += &format!("{id},{},{share:.0}\n", CLASSES[class]);
    }

    fs::create_dir_all("output")?;
    fs::write("output/predictions.csv", csv)?;
    println!(
        "\nSaved {} predictions to output/predictions.csv",
        hatchery.incubating.len()
    );

    Ok(())
}
