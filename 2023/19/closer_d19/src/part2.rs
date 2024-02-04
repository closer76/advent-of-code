use std::{cmp::Ordering, collections::VecDeque};

use closer_d19::*;

pub fn solve(input: &str) -> u64 {
    let (flows, _) = parse_data(input).unwrap();

    let init_state = State {
        min: Part {
            x: 1,
            m: 1,
            a: 1,
            s: 1,
        },
        max: Part {
            x: 4000,
            m: 4000,
            a: 4000,
            s: 4000,
        },
    };

    let mut q = VecDeque::new();
    q.push_back((String::from("in"), init_state));

    let mut accu = 0_u64;

    while let Some((name, mut state)) = q.pop_front() {
        if name == "R" {
            continue;
        } else if name == "A" {
            accu += state.eval();
            continue;
        }

        let flow = &flows[&name];
        for cond in &flow.conditions {
            match cond.ordering {
                Ordering::Greater => {
                    if state.max[cond.category] <= cond.value {
                        // all remaining values does not meet this condition
                        continue;
                    } else if state.min[cond.category] > cond.value {
                        // all remaining values meet this condition
                        q.push_back((cond.target.clone(), state.clone()));
                        break;
                    } else {
                        let mut new_state = state.clone();
                        new_state.min[cond.category] = cond.value + 1;
                        q.push_back((cond.target.clone(), new_state));

                        state.max[cond.category] = cond.value;
                    }
                }
                Ordering::Less => {
                    if state.min[cond.category] >= cond.value {
                        // all remaining values does not meet this condition
                        continue;
                    } else if state.max[cond.category] < cond.value {
                        // all remaining values meet this condition
                        q.push_back((cond.target.clone(), state.clone()));
                        break;
                    } else {
                        let mut new_state = state.clone();
                        new_state.max[cond.category] = cond.value - 1;
                        q.push_back((cond.target.clone(), new_state));

                        state.min[cond.category] = cond.value;
                    }
                }
                _ => panic!("Invalid ordering value!"),
            }
        }
    }

    accu
}

#[derive(Debug, Clone)]
struct State {
    min: Part,
    max: Part,
}

impl State {
    fn eval(&self) -> u64 {
        [
            (self.max.x - self.min.x + 1),
            (self.max.m - self.min.m + 1),
            (self.max.a - self.min.a + 1),
            (self.max.s - self.min.s + 1),
        ]
        .into_iter()
        .product()
    }
}
