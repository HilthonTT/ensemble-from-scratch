//! How the models compare, and what they learned.

use crate::world::{Score, World};
use prediction_simulator::{
    data::{self, CHECKS, STAGES, Shares},
    tree::Counts,
};
use serde::Serialize;

/// Points per side of the decision map.
const MAP: usize = 64;
/// Shell pattern, nest bond and yolk glow. An average of those does not exist.
const OPTIONS: [usize; 3] = [CHECKS, CHECKS + 1, CHECKS + 4];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelsView {
    stages: [usize; STAGES.len()],
    real: Vec<ScoreView>,
    simulated: Vec<ScoreView>,
    importance: Vec<(String, f64)>,
    /// Columns that make sense as an axis of the map.
    axes: Vec<(usize, String)>,
}

#[derive(Serialize)]
struct ScoreView {
    name: &'static str,
    accuracy: [f64; STAGES.len()],
    confusion: [Counts; 3],
}

#[derive(Serialize)]
pub struct DecisionMap {
    size: usize,
    /// Row by row, from the top left.
    shares: Vec<Shares>,
    /// Test eggs: their place from 0 to 1, and their class.
    dots: Vec<(f64, f64, usize)>,
}

pub fn view(world: &World) -> ModelsView {
    let scores = |scores: &[Score]| {
        let views = scores.iter().map(|score| ScoreView {
            name: score.name,
            accuracy: score.accuracy,
            confusion: score.confusion,
        });
        views.collect()
    };
    let columns = world.columns.iter().cloned().enumerate();
    ModelsView {
        stages: STAGES,
        real: scores(&world.real_scores),
        simulated: scores(&world.made_up_scores),
        importance: world.importance.clone(),
        axes: columns.filter(|(i, _)| !OPTIONS.contains(i)).collect(),
    }
}

/// Asks the model about every spot, while the other columns keep their usual value.
pub fn decision_map(world: &World, across: usize, up: usize) -> Option<DecisionMap> {
    let columns = [across, up];
    if columns.iter().any(|&column| column >= world.columns.len()) {
        return None;
    }
    let rows = &world.train;
    let mut egg = data::averages(rows);
    for column in OPTIONS {
        let mut counts = [0; 4];
        for (row, _) in rows {
            counts[row[column] as usize] += 1;
        }
        let most = (0..4).max_by_key(|&option| counts[option]);
        egg[column] = most.unwrap_or(0) as f64;
    }

    let values = |axis: usize| rows.iter().map(move |(egg, _)| egg[columns[axis]]);
    let low = [0, 1].map(|axis| values(axis).fold(f64::MAX, f64::min));
    let high = [0, 1].map(|axis| values(axis).fold(f64::MIN, f64::max));
    let mut shares = Vec::new();
    for y in (0..MAP).rev() {
        for x in 0..MAP {
            for (axis, step) in [x, y].into_iter().enumerate() {
                let part = (step as f64 + 0.5) / MAP as f64;
                egg[columns[axis]] = low[axis] + (high[axis] - low[axis]) * part;
            }
            shares.push(world.judge.shares(&egg));
        }
    }

    let part = |axis: usize, egg: &[f64]| {
        let value = egg[columns[axis]];
        ((value - low[axis]) / (high[axis] - low[axis])).clamp(0.0, 1.0)
    };
    let dots = world.test.iter();
    Some(DecisionMap {
        size: MAP,
        shares,
        dots: dots
            .map(|(egg, label)| (part(0, egg), part(1, egg), *label))
            .collect(),
    })
}
