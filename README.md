# ensemble-from-scratch

A random forest and logistic regression in Rust, written from scratch with no dependencies. Together they predict whether a dragon egg will be `Thriving`, `Frail` or `Dormant`.

![Demo of the terminal app: trees grow split by split as rows of colored bars, while a chart shows the forest's accuracy rising to 81.5%. Then the last tree is shown as connected nodes, and test eggs are followed to the leaf that judges them](assets/demo.gif)

## Results

Average accuracy over 15 rounds of cross-validation, where every egg is predicted by models that have not seen it:

| Model | Every score known | Scores missing |
| --- | ---: | ---: |
| Always answer Thriving | 47.2% | 47.2% |
| Forest alone | 79.3% | 74.1% |
| Logistic regression alone | 81.6% | 76.0% |
| Both together | 81.4% | 75.8% |

Scores are missing in most real incubating eggs. Adding the logistic regression clearly beats the forest alone, but it does just as well by itself: the difference is smaller than the luck of the split.

When the model gives a share of 80 to 90%, it is right 90% of the time, so `SharePercent` is a little too careful there. Below 70% it is about right.

What both together get right on one test of 400 eggs, with every score known:

| Really | Called Thriving | Called Frail | Called Dormant |
| --- | ---: | ---: | ---: |
| Thriving | **163** | 20 | 9 |
| Frail | 13 | **100** | 11 |
| Dormant | 9 | 12 | **63** |

## Run it

You need Rust 1.85 or newer.

```sh
cargo run               # print the results, save output/predictions.csv
cargo run -- evaluate   # compare the models with cross-validation, takes a moment
cargo run -- watch      # open the terminal app (Linux or macOS, 80x24 or larger)
cargo test              # run the tests
```

The app has three views. Switch with `tab` or `1` to `3`, press `?` for all keys and `q` to quit.

- **Map** shows the forest growing. Each bar is a group of eggs in the color of its most common outcome, greyer when mixed. Eggs that answer yes go to the bar below on the left, the rest to the right.
- **Nodes** shows the tree as connected boxes: the question each node splits on, what each leaf predicts, the egg count, Gini impurity and mix of outcomes. Follow yes with `←` and no with `→`, and go back with `↑`.
- **Egg** follows one test egg through a tree to its leaf, and shows how all 100 trees voted.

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
