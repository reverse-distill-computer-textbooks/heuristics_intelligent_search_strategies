# Appendix 7-B. Proof supplement for pessimistic substitution

When overestimation is allowed, compare information sources on the same problem and specify the cost cutoff or stopping condition. Replacing estimates by systematically worse ones cannot be interpreted as merely lowering their precision: a changed estimate can conceal the branch that previously established the cutoff. Keep the cost reference independent of the heuristic and avoid transferring a pruning comparison to uncontrolled end-to-end performance.

## Practice

Two admissible estimates for the same graph dominate each other in different regions. Their maximum remains admissible. Now let the second estimate overshoot the best remaining cost in one region. Can the maximum hide the cheapest route? **Answer:** Yes; the maximum inherits that overshoot, so the former guarantee does not survive.

[1984 facsimile](https://mat.uab.cat/~alseda/MasterOpt/Judea_Pearl-Heuristics_Intelligent_Search_Strategies_for_Computer_Problem_Solving.pdf#page=235)
