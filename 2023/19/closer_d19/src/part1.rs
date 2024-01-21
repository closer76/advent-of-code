use closer_d19::*;

pub fn solve(input: &str) -> u64 {
    let (flows, parts) = parse_data(input).unwrap();

    // println!("{flows:?}");
    // println!("{parts:?}");

    parts
        .iter()
        .map(|part| {
            let mut name = "in".to_owned();
            while name != "A" && name != "R" {
                name = go_next(&flows[&name], part);
            }

            if name == "A" {
                part.eval()
            } else {
                0
            }
        })
        .sum()
}

fn go_next(flow: &Flow, part: &Part) -> String {
    let hit = flow.conditions
        .iter()
        .skip_while(|cond| {
            part[cond.category].cmp(&cond.value) != cond.ordering
        })
        .next();

    match hit {
        Some(cond) => cond.target.clone(),
        None => flow.final_target.clone(),
    }
}

#[test]
fn test_go_next() {
    let flow = "s<1351:px,qqz".parse::<Flow>().unwrap();
    let part = "{x=787,m=2655,a=1222,s=2876}".parse::<Part>().unwrap();

    assert_eq!(&go_next(&flow, &part), "qqz");

    let flow = "s>2770:qs,m<1801:hdj,R".parse::<Flow>().unwrap();
    assert_eq!(&go_next(&flow, &part), "qs");
}
