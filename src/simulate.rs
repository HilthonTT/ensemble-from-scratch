//! Compares ways to hand out warm nests, and prints how they did.

use prediction_simulator::{
    data::Hatchery,
    ensemble::Ensemble,
    rng::Rng,
    sim::{
        experiment::{Plan, Progress},
        generator::Generator,
        hatchery::Config,
    },
    tree::Params,
};
use std::sync::Arc;

pub fn run(hatchery: &Hatchery, num_trees: usize, params: &Params) {
    let plan = Plan {
        config: Config::default(),
        nests: vec![5, 10, 20],
        repeats: 20,
        days: 120,
    };
    println!(
        "{} simulated hatcheries of {} days. Takes a moment.",
        plan.runs(),
        plan.days
    );

    let generator = Arc::new(Generator::fit(&hatchery.hatched));
    let model = Ensemble::fit(&hatchery.hatched, num_trees, params, &mut Rng::new(7));
    let outcomes = plan
        .run(&generator, &Arc::new(model), &Progress::default())
        .expect("nothing stops this run");

    for (i, outcome) in outcomes.iter().enumerate() {
        if i == 0 || outcomes[i - 1].nests != outcome.nests {
            println!(
                "\n{:<20}{:>16}{:>18}{:>16}",
                format!("{} warm nests", outcome.nests),
                "saved per 100",
                "gain a day",
                "nests on frail"
            );
        }
        println!(
            "{:<20}{:>9.1} ±{:>5.1}{:>11.1} ±{:>5.1}{:>15.0}%",
            outcome.policy.name(),
            outcome.saved.average,
            outcome.saved.margin,
            outcome.gain.average,
            outcome.gain.margin,
            100.0 * outcome.well_used.average,
        );
    }
    println!("\nGain is the money a day on top of having no warm nests, for the same eggs.");
    println!(
        "Assumes a warm nest saves up to {:.0}% of frail eggs. The data cannot confirm that.",
        100.0 * plan.config.care_effect
    );
}
