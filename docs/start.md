# Start here

Waterman’s 1986 guide starts with an enduring question: can you make a narrow expert decision explicit enough that someone can inspect and maintain it? Read the rules, check how facts were acquired, and test the cases where the rules should decline to act.

![Facts, rules, and an explanation trace](../diagrams/reasoning.svg)

## Reading path

Compare [representation choices](07.md) and [development stages](12.md), then use [development pitfalls](19.md) to plan tests and [the historical catalog](25.md) to compare application areas. See [edition and sources](references.md) for print provenance.

## Rule closure lab

A toy checkout policy demonstrates order-independent closure but an order-dependent explanation trace. Compare the rule engine with an independent least-model oracle. The lab implements positive, finite rules only: it does not support defaults, negation, certainty scores, or action execution.

- [Python implementation](../labs/rules.py)
- [Rust implementation](../labs/rules.rs)
- [Run the lab](../labs/README.md)
