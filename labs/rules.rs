fn close(seed: u8, rules: &[(u8, u8)]) -> (u8, Vec<usize>) {
    let mut facts = seed;
    let mut trace = Vec::new();
    loop {
        let before = facts;
        for (i, &(need, give)) in rules.iter().enumerate() {
            if facts & need == need && facts & give == 0 {
                facts |= give;
                trace.push(i);
            }
        }
        if facts == before {
            return (facts, trace);
        }
    }
}

fn main() {
    let rules = [(4, 8), (3, 4), (8, 4), (2, 2), (5, 2)];
    let mut count = 0;
    for mask in 0..(1 << rules.len()) {
        let chosen: Vec<_> = rules.iter().enumerate()
            .filter_map(|(i, &r)| (mask >> i & 1 != 0).then_some(r))
            .collect();
        for seed in 0..16 {
            let (actual, _) = close(seed, &chosen);
            let mut oracle = 15;
            for model in 0..16 {
                if model & seed == seed && chosen.iter()
                    .all(|&(n, g)| model & n != n || model & g != 0)
                {
                    oracle &= model;
                }
            }
            assert_eq!(actual, oracle);
            count += 1;
        }
    }
    assert_eq!(close(3, &rules), (15, vec![1, 0]));
    println!("verified {count} fixtures; checkout trace: 1,0");
}
