use std::collections::VecDeque;

use closer_d20::*;

pub fn solve(contents: &String) -> u64 {
    let (mut map, mut sources) = build_tables(contents);
    // println!("{:?}", map);
    // println!("{:?}", sources);

    const CLICK_COUNT: usize = 1000;
    let mut lows = 0;
    let mut highs = 0;

    for _ in 0..CLICK_COUNT {
        let mut q = VecDeque::new();
        q.push_back((String::from("Button"), false, String::from("broadcast")));

        while let Some((source, signal, sink)) = q.pop_front() {
            if signal {
                highs += 1;
            } else {
                lows += 1;
            }
            let entry = map.get_mut(&sink).unwrap();
            match entry.module {
                Module::Broadcast => {
                    for target in &entry.targets {
                        q.push_back((sink.clone(), false, target.clone()));
                    }
                }
                Module::FlipFlop(status) => {
                    if !signal {
                        entry.module = Module::FlipFlop(!status);
                        for target in &entry.targets {
                            q.push_back((sink.clone(), !status, target.clone()));
                        }
                    }
                }
                Module::Conjunction => {
                    let my_sources = sources.get_mut(&sink).unwrap();
                    *my_sources.get_mut(&source).unwrap() = signal;
                    let output = if my_sources.values().all(|&s| s) {
                        false
                    } else {
                        true
                    };
                    for target in &entry.targets {
                        q.push_back((sink.clone(), output, target.clone()));
                    }
                }
            }
        }
    }
    // println!("{lows}, {highs}");

    lows * highs
}
