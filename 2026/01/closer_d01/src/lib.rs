use std::collections::HashMap;

pub fn solve(input: &Vec<String>) -> (i64, i64) {
    let mut item_counts = HashMap::new();

    input
        .iter()
        .map(|line| line.parse::<i64>().unwrap())
        .for_each(|num| {
            item_counts.entry(num).and_modify(|c| *c += 1).or_insert(1);
        });

    let mut sorted_list = item_counts.iter().collect::<Vec<_>>();
    sorted_list.sort_by(|a, b| b.1.cmp(a.1));

    println!("{:?}", sorted_list);

    let ans1 = sorted_list
        .iter()
        .take(3)
        .map(|&(num, _)| num)
        .product::<i64>();
    let ans2 = sorted_list
        .iter()
        .rev()
        .take(3)
        .map(|&(num, _)| num)
        .product::<i64>();

    (ans1, ans2)
}

#[test]
fn short_data() {
    let lines = vec![
        "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78", "57",
        "45", "57", "76", "43", "43", "76",
    ]
    .into_iter()
    .map(|s| s.to_string())
    .collect::<Vec<_>>();

    assert_eq!(solve(&lines), (186276, 193050));
}
