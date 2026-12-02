fn calc_distance(steps: &Vec<usize>) -> usize {
    steps.iter().fold(0, |acc, x| {
        let r = acc % 6;
        let q = acc / 6;
        let ans = *x + q * 6;
        if *x > r { ans } else { ans + 6 }
    })
}

pub fn solve(input: &str) -> (usize, usize) {
    let mut steps = input
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 0,
        })
        .collect::<Vec<_>>();

    let ans1 = calc_distance(&steps);

    // The optimized steps: 
    //   - consume all the red(0) steps,
    //   - then all the violet(5) steps,
    //   - then all the blue(4) steps,
    //   - and so on...
    // So we can sort the steps in the order of [0, 5, 4, 3, 2, 1]. 
    steps.sort_by(|a, b| ((b + 5) % 6).cmp(&((a + 5) % 6)));

    // Then we feed the optimized steps into the calc_distance function.
    let ans2 = calc_distance(&steps);

    // TODO: we can actually calculate the optimal distance by merely counting
    //   the occurrences of each color and applying another formula directly,
    //   without sorting the steps. By doing this, we should be able to
    //   decrease the time complexity from O(n log n) to O(n).

    (ans1, ans2)
}

#[test]
fn test_solve() {
    assert_eq!(solve("roygbv").0, 11);
    assert_eq!(solve("vbgyor").0, 30);
    assert_eq!(solve("vvvvvv").0, 35);
    assert_eq!(solve("rybryb").1, 32);
    assert_eq!(solve("vrvbvg").1, 33);
    assert_eq!(solve("groovyyoyo").1, 55);
    assert_eq!(solve("roygbvroygbvroygbv").1, 103);
}
