<p align="center">
  <img src="assets/icon.svg" width="160" alt="A dragon egg resting in a nest">
</p>

<h1 align="center">random-forest</h1>

<p align="center">A random forest classifier in Rust, written from scratch with no dependencies.</p>

## Status

This is a learning project and a work in progress.

- [x] Decision tree that picks splits by Gini impurity
- [x] Practice data in `data/dragons/`
- [ ] Load the CSV files
- [ ] Train many trees on random samples and let them vote
- [ ] Measure accuracy on eggs the forest has not seen

For now, `src/main.rs` trains one tree on four hardcoded rows and prints two predictions.

## Run it

You need Rust 1.85 or newer.

```sh
cargo run
```

```text
Prediction: 0
Prediction: 1
```

## How the tree works

1. For every feature and every value it takes, split the rows into "at most this value" and "above it".
2. Keep the split with the lowest weighted Gini impurity, meaning the least mixed groups.
3. Repeat on each side until a group has only one label or the maximum depth is reached.
4. To predict, follow the answers down to a leaf and return its label.

A random forest grows many such trees, each on a random sample of the rows and with a random choice of features at each split. The most common answer wins.

## Data

The files in `data/dragons/` describe dragon eggs and are made up for practice.

The goal is to predict each egg's outcome: `Thriving`, `Frail` or `Dormant`.

| File | Eggs | Contents |
| --- | ---: | --- |
| `HatchedEggs.csv` | 1,600 | 16 checkup scores (1 to 10) and the outcome |
| `IncubatingEggs.csv` | 400 | The same checks, no outcome yet. `NC` means not checked |
| `EggInfo.csv` | 2,000 | Five traits per egg, matched by `EggID` |

`Tail Coil`, `Dream Activity` and `Yolk Glow` are random noise. A good model should hardly rely on them.

## License

[MIT](LICENSE)
