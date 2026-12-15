use std::collections::HashMap;

fn main() {
    let x = include_str!("./input.txt");

    println!("{:?}", solution(x));
}

fn solution(input: &str) -> (u32, u32) {
    let mut lookup: HashMap<u32, u8> = HashMap::new();

    for x in input.lines().filter_map(|x| x.parse::<u32>().ok()) {
        lookup.entry(x).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut list = lookup.into_iter().collect::<Vec<_>>();
    list.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));

    let first = list[0].0 * list[1].0 * list[2].0;
    let second = list
        .last_chunk::<3>()
        .iter()
        .map(|x| x[0].0 * x[1].0 * x[2].0)
        .product::<u32>();

    (first, second)
}
