use std::{collections::HashMap, fs, time::{SystemTime, UNIX_EPOCH, Duration}};

fn main() {
    let mut total_time: Duration = Duration::new(0, 0);
    for _ in 0..100 {
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let data: Vec<u32> = read_input().split_whitespace().filter_map(|s| s.parse::<u32>().ok()).collect();
        let set = hash_set(&data);
        let sorted = sort_to_vec(set);
        let top = sorted[sorted.len() - 3..].to_vec();
        let mut result: u32 = 1;
        for item in &top {
            result *= *item.0 as u32;
        }

        // print!("Top: {:?}", sorted);
        let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let time = end - start;
        total_time += time;

        println!("Result: {} in {:?}", result, time);
    }

    println!("\n\nAverage Time {:?}", total_time)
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
