use std::{collections::{HashMap}, fs};

fn main() {
    let data: Vec<u32> = read_input().split_whitespace().filter_map(|s| s.parse::<u32>().ok()).collect();
    let set = hash_set(&data);
    let sorted = sort_to_vec(set);
    let top = sorted[0..3].to_vec();
    let mut result: u32 = 1;
    for item in &top {
        result *= *item.0 as u32;
    }

    print!("Top: {:?}", sorted);
    print!("Result: {}", result);
}

fn read_input() -> String {
    fs::read_to_string("/home/yycholla/Projects/advent-of-code/2026/day01/input.txt").unwrap()
}

fn hash_set(data: &Vec<u32>) -> HashMap<&u32, usize> {
    let mut counts: HashMap<&u32, usize> = HashMap::new();
    for item in data {
        *counts.entry(&item).or_insert(0) += 1;
    }

    counts
}

fn sort_to_vec(map: HashMap<&u32, usize>) -> Vec<(&u32, usize)> {
    let mut sorted: Vec<(&u32, usize)> = map.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    return sorted;
}
