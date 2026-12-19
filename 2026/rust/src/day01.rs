use super::utils;

use utils::file;
use utils::path;

pub fn part1() {
    println!("Running day 1 part 1");

    let file_path = path::artifact_path("day01-input2.txt");
    let ids = file::read_file_lines(&file_path).unwrap().into_iter().map(|line| line.trim().to_string().parse::<i32>().unwrap()).collect::<Vec<i32>>();

    let mut id_counts = std::collections::HashMap::new();
    for id in ids {
        let count = id_counts.entry(id).or_insert(0);
        *count += 1;
    }
    println!("ID Counts: {:?}", id_counts);

    let mut sorted_ids = id_counts.keys().cloned().collect::<Vec<i32>>();
    sorted_ids.sort_by(|a, b| id_counts.get(b).unwrap_or(&0).cmp(id_counts.get(a).unwrap_or(&0)));
    println!("Sorted IDs: {:?}", sorted_ids);
}

pub fn part2() {
    println!("Running day 1 part 2");

    // Part 1 also printed enough for part 2
}
