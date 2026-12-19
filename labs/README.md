# A tiny checkout rule engine

Run from the repository root:

```sh
python3 labs/rules.py
rustc --edition=2021 -D warnings labs/rules.rs -o /tmp/water-rules
/tmp/water-rules
```

Four bits represent registration, availability, eligibility and reservation. A rule fires only when all prerequisite bits are set and its single conclusion is new. A cycle does nothing without a supporting seed and cannot cause infinite looping because every recorded firing adds one fact. Trace indices are zero-based in the active rule list. They describe one deterministic derivation, not all possible explanations or real reservation side effects.

The independent oracle enumerates assignments containing the seed and satisfying every implication, then intersects them. For positive Horn rules this gives the least closed assignment. The fixtures cross all 32 rule subsets with 16 seeds. This monotone example has no priorities, negation, retractions or production database.
