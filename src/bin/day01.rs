use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    let mut map = HashMap::new();

    INPUT
        .lines()
        .map(|x1| x1.parse::<i32>().unwrap())
        .for_each(|x| {
            if map.contains_key(&x) {
                map.insert(x, map.get(&x).unwrap() + 1);
            } else {
                map.insert(x, 1);
            }
        });

    let mut sorted: Vec<_> = map.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(a.1));

    print!("{}", sorted[0].0 * sorted[1].0 * sorted[2].0);
}
