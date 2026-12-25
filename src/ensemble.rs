use crate::{
    data::{self, Row, Shares},
    forest::RandomForest,
    logistic::LogisticRegression,
    rng::Rng,
    tree::Params,
};

/// The models for eggs that have had their first `checks` scores.
struct Stage {
    checks: usize,
    forest: RandomForest,
    logistic: LogisticRegression,
}

/// A random forest and a logistic regression for every checkup stage.
/// Both have an equal say, and an egg is only judged on scores its stage has.
pub struct Ensemble {
    averages: Vec<f64>,
    stages: [Stage; data::STAGES.len()],
}

impl Ensemble {
    pub fn fit(rows: &[Row], num_trees: usize, params: &Params, rng: &mut Rng) -> Self {
        let stages = data::STAGES.map(|checks| {
            let rows: Vec<Row> = rows
                .iter()
                .map(|(features, label)| (data::at_stage(features, checks), *label))
                .collect();
            Stage {
                checks,
                forest: RandomForest::fit(&rows, num_trees, params, rng),
                logistic: LogisticRegression::fit(&rows),
            }
        });

        Ensemble {
            averages: data::averages(rows),
            stages,
        }
    }

    /// What the forest and the logistic regression each say. Missing scores may be NaN.
    pub fn opinions(&self, features: &[f64]) -> [Shares; 2] {
        let mut features = features.to_vec();
        let checks = data::prepare(&mut features, &self.averages);
        let features = data::at_stage(&features, checks);

        let stage = self.stages.iter().find(|stage| stage.checks == checks);
        let stage = stage.expect("every stage has its models");
        [
            stage.forest.shares(&features),
            stage.logistic.shares(&features),
        ]
    }

    /// How likely each class is, with an equal say for both models.
    pub fn shares(&self, features: &[f64]) -> Shares {
        let [forest, logistic] = self.opinions(features);
        std::array::from_fn(|class| (forest[class] + logistic[class]) / 2.0)
    }

    pub fn predict(&self, features: &[f64]) -> usize {
        data::most_likely(&self.shares(features))
    }
}
