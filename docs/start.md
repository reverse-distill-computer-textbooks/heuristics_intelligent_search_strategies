# Start here

A heuristic can lower-bound a cost, predict a promising successor, or estimate the value of an unfinished game. These are different jobs. Write down which job you need before measuring how good the estimate is.

![Cost bound, search priority, and cutoff as three distinct roles](../diagrams/heuristic-roles.svg)

## Pick a reading path

- [Representation and strategy](01.md): decide what a solution is and what the search may discard.
- [Formal guarantees](03.md): identify the assumptions behind A* and related search policies.
- [Performance models](05.md): separate work per node from the distribution of the nodes expanded.
- [Game search](08.md): distinguish the backed-up value, the work to obtain it, and the quality of a limited-lookahead decision.

## Wall relaxation lab

Removing obstacles gives an optimistic distance. It cannot certify a route, but it can guide an exact solver that still checks walls.

- [Python](../examples/python/relaxation_and_games.py)
- [Rust](../examples/rust/relaxation_and_games.rs)

## Ordering and pruning lab

Reorder children of the same game tree. Compare root value against exhaustive minimax and count actual leaf evaluations.

[Run both experiments](../labs/README.md) or [try the synthesis questions](review.md).
