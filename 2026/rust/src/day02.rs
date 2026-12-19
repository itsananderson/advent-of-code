use std::cmp;

use super::utils;

use utils::file;
use utils::path;

fn charpos(c: &char) -> i32 {
    // switch on some known chars
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown char: {}", c),
    }
}

// r, v, b, g, y, o
// r * 6 + 5 + 6 * v(-1) + 5 + 

fn distance(a_char: &char, b_char: &char) -> i32 {

    let a: i32 = charpos(a_char);
    let b: i32 = charpos(b_char);

    if a < b { b - a } else { 6 + (b - a) }
}

fn score_path(file_path: &str) {
    let lines = file::read_file_lines(&file_path).unwrap();

    for line in lines {
        let mut score = 0;
        let mut a = 'r';
        let mut b = 'r';
        let parts: Vec<char> = line.trim().chars().collect();

        for c in parts.iter() {
            a = b;
            b = *c;
            let d: i32 = distance(&a, &b);
            score += d;
        }
        println!("Line: {},\n Score: {}", line, score);
    }
}

pub fn part1() {
    println!("Running day 2 part 1");

    let file_path = path::artifact_path("day02-input1.txt");

    score_path(&file_path);

    let file_path = path::artifact_path("day02-input2.txt");
    score_path(&file_path);
}

pub fn part2() {
    println!("Running day 2 part 2");

    let file_path = path::artifact_path("day02-input2.txt");
    let chars = file::read_file(&file_path).unwrap().trim().to_string().chars().collect::<Vec<char>>();

    let char_counts = chars.iter().fold(std::collections::HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });
    println!("Character counts: {:?}", char_counts);

    let r_count = char_counts.get(&'r').unwrap_or(&0);
    let o_count = char_counts.get(&'o').unwrap_or(&0);
    let y_count = char_counts.get(&'y').unwrap_or(&0);
    let g_count = char_counts.get(&'g').unwrap_or(&0);
    let b_count = char_counts.get(&'b').unwrap_or(&0);
    let v_count = char_counts.get(&'v').unwrap_or(&0);

    let char_order = vec!['v', 'b', 'g', 'y', 'o'];

    let mut score = r_count * 6;
    let mut cur_char = 'r';

    for next_char in char_order.iter() {
        let d = distance(&cur_char, next_char);
        let count = char_counts.get(next_char).unwrap_or(&0);
        if *count > 0 {
            println!("Distance from {} to {}: {}, count: {}", cur_char, next_char, d, count);
            score += d + (6 * (count-1));
            cur_char = *next_char;
        }
    }


    println!("Total score: {}", score);
}
