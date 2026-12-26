//! Shows why an incubating egg gets its prediction, also with other scores or traits.

use crate::cli::{self, BOLD, COLORS, DIM, paint};
use decision_simulator::{
    data::{self, CHECKS, CLASSES, Hatchery, most_likely},
    ensemble::Ensemble,
    explain::explain,
    rng::Rng,
};

/// Eggs to compare with.
const OTHERS: usize = 200;
/// Reasons to show. The others share one line.
const SHOWN: usize = 8;
const BAR: f64 = 24.0;

/// A column with the value it should get.
type Change = (usize, f64);

pub fn run(hatchery: &Hatchery, model: &Ensemble, id: &str, changes: &[Change]) {
    let real = find(hatchery, id).expect("checked before");
    let mut egg = real.to_vec();
    for &(column, value) in changes {
        egg[column] = value;
    }

    let shares = model.shares(&egg);
    let guess = most_likely(&shares);
    let checks = egg[..CHECKS].iter().filter(|v| !v.is_nan()).count();
    let title = format!(
        "Egg {id}: {}, {:.0}% sure",
        CLASSES[guess],
        100.0 * shares[guess]
    );
    println!("{}", paint(&title, BOLD));
    println!("{checks} of {CHECKS} checks known");
    for &(column, value) in changes {
        let before = match real[column] {
            v if v.is_nan() => "not checked yet".to_owned(),
            v => format!("really {}", show(column, v)),
        };
        let name = &hatchery.columns[column];
        println!("What if: {name} {}, {before}", show(column, value));
    }

    println!();
    let before = model.shares(real);
    for (class, name) in CLASSES.iter().enumerate() {
        let bar = bar(shares[class]);
        let was = if changes.is_empty() {
            String::new()
        } else {
            format!("  was {:.0}%", 100.0 * before[class])
        };
        println!(
            "  {name:<10}{:>4.0}%  {}{}",
            100.0 * shares[class],
            paint(&bar, COLORS[class]),
            paint(&was, DIM)
        );
    }

    let others = &hatchery.hatched[..OTHERS.min(hatchery.hatched.len())];
    let explanation = explain(&egg, others, &mut Rng::new(1), |egg| model.shares(egg));
    let mut reasons: Vec<(usize, f64)> = (explanation.effects.iter())
        .map(|(column, effect)| (*column, effect[guess]))
        .collect();
    reasons.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    println!(
        "\nWhy {}? An average egg gets {:.0}%. This moved it, in points:\n",
        CLASSES[guess],
        100.0 * explanation.usual[guess]
    );

    let averages = data::averages(&hatchery.hatched);
    let (shown, rest) = reasons.split_at(SHOWN.min(reasons.len()));
    let longest = shown[0].1.abs().max(0.01);
    for &(column, effect) in shown {
        let usual = match data::options(column) {
            Some(_) => String::new(),
            None => format!("usually {:.1}", averages[column]),
        };
        let color = if effect > 0.0 { COLORS[guess] } else { DIM };
        println!(
            "  {:<20}{:>10}  {}{:>5}  {}",
            hatchery.columns[column],
            show(column, egg[column]),
            paint(&format!("{usual:<13}"), DIM),
            points(effect),
            paint(&bar(effect.abs() / longest), color)
        );
    }
    if !rest.is_empty() {
        let sum = rest.iter().map(|(_, effect)| effect).sum();
        let name = format!("{} smaller reasons", rest.len());
        println!("  {name:<45}{:>5}", points(sum));
    }
}

fn find<'a>(hatchery: &'a Hatchery, id: &str) -> Option<&'a [f64]> {
    let egg = hatchery.incubating.iter().find(|(egg, _)| egg == id)?;
    Some(&egg.1)
}

/// Checks the egg and reads changes like `heartbeat-rhythm=4`, before any slow work.
pub fn parse(hatchery: &Hatchery, words: &[String]) -> Result<(String, Vec<Change>), String> {
    let eggs = &hatchery.incubating;
    let example = &eggs[0].0;
    let Some((id, changes)) = words.split_first() else {
        return Err(format!("which egg? For example: why {example}"));
    };
    if find(hatchery, id).is_none() {
        let last = &eggs[eggs.len() - 1].0;
        return Err(format!(
            "there is no incubating egg '{id}', they go from {example} to {last}"
        ));
    }
    let changes: Result<_, _> = changes
        .iter()
        .map(|c| change(&hatchery.columns, c))
        .collect();
    Ok((id.clone(), changes?))
}

fn change(columns: &[String], text: &str) -> Result<Change, String> {
    let (name, value) = text
        .split_once('=')
        .ok_or(format!("'{text}' should look like shell-hardness=8"))?;
    let column = columns
        .iter()
        .position(|column| plain(column) == plain(name))
        .ok_or_else(|| {
            let names: Vec<String> = columns.iter().map(|c| typed(c)).collect();
            format!("there is no '{name}', only {}", names.join(", "))
        })?;

    if let Some(options) = data::options(column) {
        let option = options.iter().position(|o| plain(o) == plain(value));
        let option = option.ok_or(format!(
            "{} is one of {}, not '{value}'",
            columns[column],
            options.join(", ")
        ))?;
        return Ok((column, option as f64));
    }
    let range = match column {
        ..CHECKS => 1.0..=10.0,
        LUNAR_AFFINITY => -1.0..=1.0,
        _ => 0.0..=100.0,
    };
    Ok((column, cli::number(&columns[column], value, range)?))
}

const LUNAR_AFFINITY: usize = CHECKS + 3;

/// The letters only, so "Shell Hardness", shell-hardness and ShellHardness are the same.
fn plain(name: &str) -> String {
    let letters = name.chars().filter(|c| c.is_alphanumeric());
    letters.collect::<String>().to_lowercase()
}

/// A name that needs no quotes in a terminal.
fn typed(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

fn show(column: usize, value: f64) -> String {
    match data::options(column) {
        Some(options) => options[value as usize].to_owned(),
        None if value.fract() == 0.0 => format!("{value:.0}"),
        None => format!("{value:.2}"),
    }
}

fn points(effect: f64) -> String {
    match (100.0 * effect).round() as i32 {
        0 => "0".to_owned(),
        points => format!("{points:+}"),
    }
}

fn bar(part: f64) -> String {
    "█".repeat((part * BAR).round() as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_changes_the_way_people_type_them() {
        let mut columns = vec!["Shell Hardness".to_owned()];
        columns.resize(CHECKS, "Other".to_owned());
        columns.push("Shell Pattern".to_owned());

        assert_eq!(change(&columns, "shell-hardness=8"), Ok((0, 8.0)));
        assert_eq!(change(&columns, "Shell Hardness=8"), Ok((0, 8.0)));
        assert_eq!(change(&columns, "shellpattern=CRACKED"), Ok((CHECKS, 3.0)));
        for wrong in [
            "shell-hardness",
            "shell-hardness=11",
            "shell-pattern=5",
            "x=1",
        ] {
            assert!(change(&columns, wrong).is_err(), "{wrong}");
        }
    }
}
