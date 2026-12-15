# Synthesis and self-checks

## Can a cheaper estimate lose to a tighter estimate?

Yes. A tighter lower bound might save frontier expansions, but calculating it may dominate elapsed time. Benchmark both estimates on fixed instances, record expansions and time, and check tie behavior separately.

## When is an estimate safe for pruning?

When it bounds every completion represented by the pruned candidate in the right direction. A score that merely works well on average is useful for ordering, not sufficient for an exact cutoff.

## Why can a consistent A-star estimate still be weak?

Consistency constrains how fast the estimate can drop across an edge. The zero estimate obeys it with nonnegative weights but gives essentially no goal discrimination.

## Does a cheaper relaxed solution make the original problem feasible?

No. Every original solution may map into the relaxed problem, but not every relaxed solution maps back. A solid wall can disconnect a grid even when the wall-free model predicts only two moves.

## What stays fixed when game moves are reordered?

With exhaustive fixed-depth minimax or exact full-window alpha-beta and an unchanged leaf evaluator, the minimax value stays fixed. Work can change greatly. A time cap may change which depth is completed, and ties may change the move returned.

## Why can deeper lookahead disappoint?

Leaves may have correlated errors or a biased score, and maximization and minimization select extremes. Look at actual move quality on controlled trees as well as leaf counts. Do not infer decision quality from search depth alone.

## How do you compare a risk-based policy to exact search?

Use the same instances and record solution cost, work, and empirical failure frequency at a stated tolerance. The estimate’s statistical assumptions and the optimizer’s worst-case guarantees are separate.
