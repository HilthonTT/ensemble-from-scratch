# ensemble-from-scratch

A random forest and logistic regression in Rust, written from scratch with no dependencies. Together they predict whether a dragon egg will be `Thriving`, `Frail` or `Dormant`.

![Demo of the watch view: trees grow split by split as rows of colored bars, while a chart shows the forest's accuracy rising from 70% to 81.5%. Then the last tree is shown as connected nodes, followed down to its leaves](assets/demo.gif)

## Results

The models learn from 1,200 eggs and are tested on 400 they have not seen.

| Test eggs | Model | Accuracy |
| --- | --- | ---: |
| Every score known | Forest alone | 81.5% |
| Every score known | Forest + logistic regression | 81.5% |
| Scores missing, like in real incubating eggs | Forest + logistic regression | 76.0% |

How the combined model does per outcome, with every score known:

| Really | Called Thriving | Called Frail | Called Dormant |
| --- | ---: | ---: | ---: |
| Thriving | **163** | 20 | 9 |
| Frail | 13 | **100** | 11 |
| Dormant | 9 | 12 | **63** |

## Run it

You need Rust 1.85 or newer.

```sh
cargo run            # print the results, save output/predictions.csv
cargo run -- watch   # watch the forest grow (Linux or macOS terminal, 64x20 or larger)
```

In `watch`, each bar is a group of eggs in the color of its most common outcome, greyer when mixed. Eggs that answer yes to its question go to the bar below on the left, the rest to the right. Press `space` to pause, `←`/`→` to browse trees, `+`/`-` to change speed and `q` to quit.

Press `tab` to see the tree as connected nodes instead. Root and internal nodes show the question they split on, leaves show their prediction, and each has its egg count, Gini impurity and mix of outcomes. Follow the yes side with `←` and the no side with `→`, go back with `↑`, and switch trees with `n`/`p`.

## How it works

1. Each of the 100 trees gets its own random sample of the eggs.
2. At each split, it tries 5 random features and keeps the question that leaves the least mixed groups (lowest Gini impurity).
3. It stops at 8 levels of questions, or when no split helps.
4. Every tree gives the class shares of the leaf an egg lands in, and the forest averages them.
5. A logistic regression, also written from scratch, adds up weighted scores. It has an equal say with the forest.
6. Most incubating eggs still miss their later scores, so there is a pair of models for the first 4, 8, 12 and 16 scores. The final predictions learn from all 1,600 hatched eggs.

## Data

`data/dragons/` is made up for practice. `HatchedEggs.csv` has 1,600 eggs with 16 checkup scores and their outcome, `IncubatingEggs.csv` has 400 without an outcome (`NC` means not checked), and `EggInfo.csv` has five more traits for each egg. `Tail Coil`, `Dream Activity` and `Yolk Glow` are random noise.

## License

[MIT](LICENSE)
