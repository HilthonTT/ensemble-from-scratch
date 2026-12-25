mod data;
mod forest;
mod metrics;
mod rng;
mod tree;
mod tui;

use data::CLASSES;
use forest::RandomForest;
use rng::Rng;
use std::{env, error::Error, fs};
use tree::Params;

const TREES: usize = 100;

fn main() -> Result<(), Box<dyn Error>> {
    let hatchery = data::load("data/dragons")?;
    let (train, test) = data::split(hatchery.hatched, &mut Rng::new(42));

    let params = Params {
        max_depth: 8,
        min_leaf: 3,
        max_features: 5,
    };
    let mut rng = Rng::new(7);
    let forest = RandomForest::fit(&train, TREES, &params, &mut rng);

    if env::args().nth(1).as_deref() == Some("watch") {
        return tui::watch(&forest, &hatchery.columns, &test);
    }

    let predict = |features: &[f64]| forest.predict(features);

    println!(
        "Accuracy on test eggs: {:.1}%",
        100.0 * metrics::accuracy(&test, predict)
    );

    println!(
        "\n{:<16}{:>10}{:>10}{:>10}",
        "really, called", CLASSES[0], CLASSES[1], CLASSES[2]
    );
    for (name, row) in CLASSES.iter().zip(metrics::confusion(&test, predict)) {
        println!("{name:<16}{:>10}{:>10}{:>10}", row[0], row[1], row[2]);
    }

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

    let mut csv = String::from("EggID,Prediction,VotePercent\n");
    for (id, features) in &hatchery.incubating {
        let class = forest.predict(features);
        let share = 100 * forest.votes(features)[class] / TREES;
        csv += &format!("{id},{},{share}\n", CLASSES[class]);
    }
    fs::create_dir_all("output")?;
    fs::write("output/predictions.csv", csv)?;
    println!(
        "\nSaved {} predictions to output/predictions.csv",
        hatchery.incubating.len()
    );

    Ok(())
}
