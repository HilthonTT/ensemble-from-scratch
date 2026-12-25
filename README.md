<p align="center">
  <img src="assets/icon.svg" width="120" alt="A dragon egg resting in a nest">
</p>

<h1 align="center">random-forest</h1>

<p align="center">A random forest classifier in Rust, written from scratch with no dependencies.</p>

It learns from 1,200 dragon eggs whether an egg will be `Thriving`, `Frail` or `Dormant`, and gets 81.5% right on 400 eggs it has not seen.

## Run it

You need Rust 1.85 or newer.

```sh
cargo run            # print the results, save output/predictions.csv
cargo run -- watch   # watch the forest grow (Linux or macOS terminal, 64x20 or larger)
```

![The watch view: a finished tree drawn as rows of colored bars, above a chart of the forest's accuracy](assets/watch.png)

In `watch`, each bar is a group of eggs in the color of its most common outcome, greyer when mixed. Eggs that answer yes to its question go to the bar below on the left, the rest to the right. Press `space` to pause, `←`/`→` to browse trees, `+`/`-` to change speed and `q` to quit.

## How it works

1. Each of the 100 trees gets its own random sample of the eggs.
2. At each split, it tries 5 random features and keeps the question that leaves the least mixed groups (lowest Gini impurity).
3. It stops at 8 levels of questions, or when no split helps.
4. The trees vote, and the most common answer wins.

## Data

`data/dragons/` is made up for practice. `HatchedEggs.csv` has 1,600 eggs with 16 checkup scores and their outcome, `IncubatingEggs.csv` has 400 without an outcome (`NC` means not checked), and `EggInfo.csv` has five more traits for each egg. `Tail Coil`, `Dream Activity` and `Yolk Glow` are random noise.

## License

[MIT](LICENSE)
