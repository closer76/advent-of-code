use std::collections::HashMap;
use std::collections::VecDeque;

use closer_d20::*;

pub fn solve(contents: &String) -> u64 {
    let (mut map, mut sources) = build_tables(contents);
    // println!("{:?}", map);
    // println!("{:?}", sources);

    const CLICK_COUNT: usize = 30000;
    let mut loop_counter: HashMap<String, Vec<usize>> =
        HashMap::from_iter(sources["vr"].iter().map(|(name, _)| (name.clone(), vec![])));

    for click in 0..CLICK_COUNT {
        let mut q = VecDeque::new();
        q.push_back((String::from("Button"), false, String::from("broadcast")));

        while let Some((source, signal, sink)) = q.pop_front() {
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
                    let output = !my_sources.values().all(|&s| s);

                    // Records click count if inputs of "vr" outputs H
                    if output {
                        loop_counter.get_mut(&sink).map(|v| v.push(click + 1));
                    }

                    for target in &entry.targets {
                        q.push_back((sink.clone(), output, target.clone()));
                    }
                }
            }
        }
    }

    // for (k, v) in &loop_counter {
    //     println!("{}:", k);
    //     for c in v {
    //         println!("{:6}", c);
    //     }
    // }

    loop_counter
        .into_iter()
        .fold(1, |acc, (_, v)| acc * v[0] / gcd::binary_usize(acc, v[0])) as u64
}
