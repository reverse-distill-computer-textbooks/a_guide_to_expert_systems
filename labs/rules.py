def close(seed, rules):
    facts, trace = seed, []
    while True:
        before = facts
        for i, (need, give) in enumerate(rules):
            if facts & need == need and not facts & give:
                facts |= give
                trace.append(i)
        if facts == before:
            return facts, trace


def main():
    # Facts: registered, available, eligible, reserved.
    rules = [(4, 8), (3, 4), (8, 4), (2, 2), (5, 2)]
    count = 0
    for mask in range(1 << len(rules)):
        chosen = [r for i, r in enumerate(rules) if mask >> i & 1]
        for seed in range(16):
            actual, _ = close(seed, chosen)
            oracle = 15
            for model in range(16):
                if (model & seed == seed and
                        all(model & n != n or model & g for n, g in chosen)):
                    oracle &= model
            assert actual == oracle
            count += 1
    assert close(3, rules) == (15, [1, 0])
    print(f"verified {count} fixtures; checkout trace: 1,0")


if __name__ == "__main__":
    main()
