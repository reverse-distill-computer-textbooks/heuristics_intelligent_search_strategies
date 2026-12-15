# Two controlled experiments

Both programs are dependency-free. Run from the repository root:

```sh
python3 examples/python/relaxation_and_games.py
python3 examples/python/relaxation_and_games.py --test
rustc --edition=2021 -D warnings examples/rust/relaxation_and_games.rs -o /tmp/pearl-lab
/tmp/pearl-lab
/tmp/pearl-lab --test
rustc --edition=2021 -D warnings --test examples/rust/relaxation_and_games.rs -o /tmp/pearl-test
/tmp/pearl-test
```

**Wall relaxation:** The unobstructed grid has distance 2; adding only the center wall forces an exact cost of 4; closing the middle column leaves no path. The tests compare shortest-path traversals and relaxed-distance inequalities over small wall configurations, including disconnected grids.

**Game ordering:** The tree’s value is 7 with either child order; the two alpha-beta walks read 3 and 4 leaves respectively. An exhaustive minimax calculation is the value oracle, not a performance prediction for real games. Tests enumerate small leaf-value vectors under both orders.
