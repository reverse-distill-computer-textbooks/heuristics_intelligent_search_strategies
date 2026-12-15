# Appendix 9-A. Following the first game-search proof

Read this appendix alongside the SCOUT analysis. In a test-before-evaluate strategy, between consecutive successor tests the incumbent changes only after a candidate passes the comparison and its value is evaluated. Condition the analysis on the value currently held, not just the number of candidates processed.

**Try it:** At a MAX node with incumbent 4, let later exact child values be 2, 6, and 5. **Check:** all three can require tests, but only the child valued 6 requires a full evaluation after the test.
