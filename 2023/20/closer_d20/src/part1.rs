use std::{
    collections::{HashMap, VecDeque, BTreeMap},
    ops::Not,
};

use anyhow::Result;
use closer_d20::*;

pub fn solve(input: &str) -> Result<u64> {
    let v = input.lines().map(parse_line).collect::<Result<Vec<_>>>()?;
    let mut modules: BTreeMap<String, Module> = BTreeMap::from_iter(
        v.iter()
            .map(|(name, module, _)| (name.clone(), module.clone())),
    );

    v.iter().for_each(|(name, _, targets)| {
        for target in targets {
            modules
                .get_mut(target)
                .map(|module| module.add_input(&name));
        }
    });

    let targets: HashMap<String, Vec<String>> =
        HashMap::from_iter(v.into_iter().map(|(name, _, targets)| (name, targets)));

    let mut q = VecDeque::new();
    let mut history = HashMap::new();   // WTF we don't even need this to solve Part 1!! -_-

    let mut sum_h = 0_u64;
    let mut sum_l = 0_u64;

    for i in 0..1000 {
        // println!("======= Loop {}:", i);
        q.push_back((String::from("broadcaster"), String::new(), Pulse::L));

        if let Some((old_i, (_, _))) = history.get(&modules) {
            println!("Hit! {old_i} == {i}");
            // break;
        }
        let backup = modules.clone();

        let mut count_h = 0_u64;
        let mut count_l = 0_u64;

        while let Some((name, src, pulse)) = q.pop_front() {
            // println!("{} <- {:?}", name, pulse);
            match pulse {
                Pulse::H => count_h += 1,
                Pulse::L => count_l += 1,
            };

            let module = modules.get_mut(&name);
            match (module, pulse) {
                (Some(Module::FlipFlop(is_on)), Pulse::L) => {
                    targets[&name].iter().for_each(|target| {
                        q.push_back((
                            target.clone(),
                            name.clone(),
                            if *is_on { Pulse::L } else { Pulse::H },
                        ));
                    });
                    *is_on = is_on.not();
                }
                (Some(Module::Conjunction(inputs)), _) => {
                    inputs
                        .entry(src.clone())
                        .and_modify(|input| *input = pulse)
                        .or_insert(pulse);
                    let output = if inputs.values().all(Pulse::is_h) {
                        Pulse::L
                    } else {
                        Pulse::H
                    };
                    targets[&name].iter().for_each(|target| {
                        q.push_back((target.clone(), name.clone(), output));
                    });
                }
                (Some(Module::Broadcast), _) => targets[&name]
                    .iter()
                    .for_each(|target| q.push_back((target.clone(), name.clone(), pulse))),
                _ => (),
            }
        }

        history.insert(backup, (i, (count_h, count_l)));
        sum_h += count_h;
        sum_l += count_l;
    }
    println!("{sum_h},{sum_l}");

    Ok(sum_h * sum_l)
}
