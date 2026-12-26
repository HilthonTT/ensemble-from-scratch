use crate::{
    data::{CHECKS, CLASSES, STAGES, Shares},
    logistic::expand,
    rng::Rng,
};

/// Neurons in the hidden layer.
const HIDDEN: usize = 24;
/// How far one lesson moves the weights.
const STEP: f64 = 0.02;

/// A small neural network that learns from one egg at a time.
#[derive(Clone)]
pub struct Network {
    /// Running average and spread of every column, as there is no training set to measure.
    scales: Vec<Scale>,
    /// Per hidden neuron: a weight for every input, then a constant.
    hidden: Vec<Vec<f64>>,
    /// Per class: a weight for every hidden neuron, then a constant.
    output: [Vec<f64>; CLASSES.len()],
}

#[derive(Clone, Default)]
struct Scale {
    count: f64,
    average: f64,
    squares: f64,
}

impl Scale {
    fn add(&mut self, value: f64) {
        self.count += 1.0;
        let before = value - self.average;
        self.average += before / self.count;
        self.squares += before * (value - self.average);
    }

    fn apply(&self, value: f64) -> f64 {
        let spread = (self.squares / self.count.max(1.0)).sqrt();
        (value - self.average) / spread.max(0.1)
    }
}

impl Network {
    pub fn new(rng: &mut Rng) -> Self {
        // Three number traits and two traits with four options come after the scores.
        let columns = CHECKS + 3 + 2 * 4;
        let inputs = columns + CHECKS;
        // Small random weights, or every neuron would learn the same thing.
        let size = (1.0 / inputs as f64).sqrt();
        let hidden = (0..HIDDEN).map(|_| (0..=inputs).map(|_| size * rng.normal()).collect());
        Network {
            scales: vec![Scale::default(); columns],
            hidden: hidden.collect(),
            output: std::array::from_fn(|_| vec![0.0; HIDDEN + 1]),
        }
    }

    /// How likely each class is. Missing scores may be NaN.
    pub fn shares(&self, features: &[f64]) -> Shares {
        self.forward(&self.inputs(features)).1
    }

    /// Scaled columns, then a 1 for every score that is known. Missing scores may be NaN.
    fn inputs(&self, features: &[f64]) -> Vec<f64> {
        let columns = expand(features);
        let scaled = columns.iter().zip(&self.scales).map(|(value, scale)| {
            if value.is_nan() {
                0.0
            } else {
                scale.apply(*value)
            }
        });
        let known = features[..CHECKS]
            .iter()
            .map(|v| if v.is_nan() { 0.0 } else { 1.0 });
        scaled.chain(known).collect()
    }

    /// What every hidden neuron says, then the share of every class.
    fn forward(&self, inputs: &[f64]) -> (Vec<f64>, Shares) {
        let hidden: Vec<f64> = self.hidden.iter().map(|w| sum(w, inputs).tanh()).collect();
        let totals = self.output.each_ref().map(|w| sum(w, &hidden));
        let highest = totals.iter().copied().fold(f64::MIN, f64::max);
        let powers = totals.map(|total| (total - highest).exp());
        let all: f64 = powers.iter().sum();
        (hidden, powers.map(|power| power / all))
    }

    /// Updates the averages. Call this once per egg, before it is learned.
    pub fn meet(&mut self, features: &[f64]) {
        for (scale, value) in self.scales.iter_mut().zip(expand(features)) {
            if !value.is_nan() {
                scale.add(value);
            }
        }
    }

    /// One lesson: guess, see how wrong that was, and move every weight a little.
    pub fn learn(&mut self, features: &[f64], label: usize) {
        let inputs = self.inputs(features);
        let (hidden, shares) = self.forward(&inputs);
        let errors: Shares =
            std::array::from_fn(|class| shares[class] - if class == label { 1.0 } else { 0.0 });

        // How much each hidden neuron was to blame. Needs the old output weights.
        let blame: Vec<f64> = (0..HIDDEN)
            .map(|i| {
                let from_outputs: f64 = (0..CLASSES.len())
                    .map(|c| errors[c] * self.output[c][i])
                    .sum();
                from_outputs * (1.0 - hidden[i] * hidden[i])
            })
            .collect();

        for (weights, error) in self.output.iter_mut().zip(errors) {
            nudge(weights, &hidden, error);
        }
        for (weights, error) in self.hidden.iter_mut().zip(blame) {
            nudge(weights, &inputs, error);
        }
    }
}

/// Weight times value for every input, plus the constant at the end.
fn sum(weights: &[f64], inputs: &[f64]) -> f64 {
    let parts: f64 = weights.iter().zip(inputs).map(|(w, x)| w * x).sum();
    parts + weights[inputs.len()]
}

fn nudge(weights: &mut [f64], inputs: &[f64], error: f64) {
    for (weight, value) in weights.iter_mut().zip(inputs.iter().chain(&[1.0])) {
        *weight -= STEP * error * value;
    }
}

/// Eggs to look back at after every new one.
const REVIEWS: usize = 16;
/// The oldest eggs are forgotten, so the learner can follow a world that changes.
const MEMORY: usize = 300;

/// A network with a memory, so it does not forget old eggs while it learns new ones.
pub struct Learner {
    network: Network,
    memory: Vec<(Vec<f64>, usize)>,
    pub seen: usize,
    rng: Rng,
}

impl Learner {
    pub fn new(mut rng: Rng) -> Self {
        Learner {
            network: Network::new(&mut rng),
            memory: Vec::new(),
            seen: 0,
            rng,
        }
    }

    pub fn shares(&self, features: &[f64]) -> Shares {
        self.network.shares(features)
    }

    /// Learns from an egg that hatched, then reviews some older ones.
    pub fn hatched(&mut self, features: &[f64], label: usize) {
        self.network.meet(features);
        let egg = (features.to_vec(), label);
        if self.memory.len() < MEMORY {
            self.memory.push(egg);
        } else {
            self.memory[self.seen % MEMORY] = egg;
        }
        let newest = self.seen % MEMORY;
        self.seen += 1;

        self.lesson(newest);
        for _ in 0..REVIEWS {
            let old = self.rng.below(self.memory.len());
            self.lesson(old);
        }
    }

    /// Hides the later checks at random, as most guesses are made before all are done.
    fn lesson(&mut self, index: usize) {
        let (mut features, label) = self.memory[index].clone();
        let known = [0, STAGES[0], STAGES[1], STAGES[2], STAGES[3]][self.rng.below(5)];
        features[known..CHECKS].fill(f64::NAN);
        self.network.learn(&features, label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All scores the same, then the five traits.
    fn egg(score: f64) -> Vec<f64> {
        let mut features = vec![score; CHECKS];
        features.extend([0.0; 5]);
        features
    }

    #[test]
    fn knows_nothing_at_first() {
        let network = Network::new(&mut Rng::new(1));
        assert_eq!(network.shares(&egg(5.0)), [1.0 / 3.0; 3]);
    }

    #[test]
    fn learns_something_a_straight_line_cannot() {
        // Middle scores are one class, low and high scores the other.
        let mut learner = Learner::new(Rng::new(1));
        for i in 0..600 {
            let score = 1 + i % 9;
            learner.hatched(&egg(score as f64), usize::from((4..=6).contains(&score)));
        }
        let guess = |score| crate::data::most_likely(&learner.shares(&egg(score)));
        assert_eq!([1.0, 5.0, 9.0].map(guess), [0, 1, 0]);
    }

    #[test]
    fn backpropagation_matches_the_measured_slope() {
        let mut network = Network::new(&mut Rng::new(3));
        for score in 1..=9 {
            network.meet(&egg(score as f64));
            network.learn(&egg(score as f64), score % 3);
        }
        let loss = |n: &Network| -n.shares(&egg(7.0))[1].ln();
        // Move one weight a tiny bit, and see how the loss reacts.
        let mut moved = network.clone();
        moved.hidden[2][5] += 1e-6;
        let measured = (loss(&moved) - loss(&network)) / 1e-6;

        let before = network.hidden[2][5];
        network.learn(&egg(7.0), 1);
        let worked_out = (before - network.hidden[2][5]) / STEP;
        assert!((measured - worked_out).abs() < 1e-4);
    }
}
