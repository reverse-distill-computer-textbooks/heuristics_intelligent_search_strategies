# Appendix 7-A. Why path barriers can rise

The appendix proves a large-depth statement about the maximum evaluation on the solution path. On that path the true cost already paid plus the true distance remaining is constant. Thus each overestimate adds directly to that constant; only one large overshoot is needed to lift the barrier. To bound the event that the maximum stays low, multiply the probabilities of each relevant node staying below its scaled threshold. The proof exploits a block of indices with comparable scales and a uniform positive lower bound on their chances of exceeding the threshold. This argument does not carry over to perfectly shared heuristic errors.

## Practice

Assume 12 independent trials each exceed the target with probability 1/4. The chance that the maximum stays at or below the target is (3/4)^12, about 3.2%. If all trials are identical copies of a single random variable it is 75% instead.

[1984 facsimile](https://mat.uab.cat/~alseda/MasterOpt/Judea_Pearl-Heuristics_Intelligent_Search_Strategies_for_Computer_Problem_Solving.pdf#page=233)
