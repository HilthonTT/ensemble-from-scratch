mod data;
mod metrics;
mod rng;
mod tree;

use metrics::accuracy;
use rng::Rng;
use std::error::Error;
use tree::{DecisionTree, Params};

fn main() -> Result<(), Box<dyn Error>> {
    let hatchery = data::load("data/dragons")?;
    let (train, test) = data::split(hatchery.hatched, &mut Rng::new(42));

    let everyone: Vec<usize> = (0..train.len()).collect();
    let params = Params {
        max_depth: 8,
        min_leaf: 3,
        max_features: hatchery.columns.len(),
    };
    let tree = DecisionTree::fit(&train, &everyone, &params, &mut Rng::new(7));
    println!(
        "On training eggs: {:.1}%",
        100.0 * metrics::accuracy(&train, |f| tree.predict(f))
    );
    println!(
        "On test eggs:     {:.1}%",
        100.0 * metrics::accuracy(&test, |f| tree.predict(f))
    );

    Ok(())
}
