# Appendix 5-C. Proof supplement for the random-cost tree

Read this proof with the random-cost model from Chapter 5, not as a deterministic search bound. Track separately the number of available descendants, the event that a branch stays relevant, and the amount of work before the first sufficiently good solution. High expected frontier size need not describe a typical run when a few surviving families dominate the mean.

## Practice

In an independent toy two-child tree, each child survives a local test with probability p. Show that the expected number of survivors at depth d is (2p)^d by linearity of expectation over the 2^d root-to-leaf paths. Why does this not prove that the number of survivors equals its expectation? Two paths can share the same early test.

[1984 facsimile](https://mat.uab.cat/~alseda/MasterOpt/Judea_Pearl-Heuristics_Intelligent_Search_Strategies_for_Computer_Problem_Solving.pdf#page=186)
