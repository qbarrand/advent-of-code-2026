use std::{collections::HashMap, io::stdin};

fn main() {
    let mut input = String::new();
    let mut numbers: HashMap<i32, i32> = HashMap::new();

    while stdin().read_line(&mut input).is_ok() {
        let key_raw = input.trim();

        if key_raw.is_empty() {
            break;
        }

        let key = key_raw
            .parse::<i32>()
            .expect(&format!("{}: invalid integer", input).to_string());

        *numbers.entry(key).or_default() += 1;

        input.clear();
    }

    let mut kv: Vec<(i32, i32)> = numbers.into_iter().collect();
    kv.sort_unstable_by(|a, b| a.1.cmp(&b.1).reverse());

    let acc_fn = |acc: i32, (key, _): &(i32, i32)| acc * key;

    let part1 = kv.iter().take(3).fold(1, acc_fn);

    println!("Part 1: {}", part1);

    let part2 = kv.iter().rev().take(3).fold(1, acc_fn);

    println!("Part 2: {}", part2);
}
