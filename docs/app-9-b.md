# Appendix 9-B. Checking the sixth game-search theorem

Keep the proof’s event structure separate from the simpler counting identity used to summarize it. One can check a proposed characterization of an examined node on a tiny tree by logging each leaf event and comparing the predicted and actual visit vectors before summing them.

**Try it:** Suppose two leaves have examination probabilities 0.7 and 0.4. What does that tell you about expected work? **Check:** the expected count is 1.1, regardless of dependence; it does not identify the chance both leaves are examined.
