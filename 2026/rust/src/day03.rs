use std::cmp;

use super::utils;

use utils::file;
use utils::path;


fn count_squares(grid: &Vec<Vec<char>>) -> usize {
    let mut count = 0;

    // Traverse row by row
    // Then column by column looking for top-left corners of squares
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '#' {
                // Found candidate top-left corner
                for dy in 1..grid.len()-y {
                    if grid[y+dy][x] == '#' {
                        // Found candidate bottom-left corner
                        // This also tells us the hypothetical square size is dy
                        if x + dy >= grid[0].len() {
                            // The square would go out of bounds, so skip this candidate
                            continue;
                        } else if grid[y][x + dy] == '#' && grid[y+dy][x + dy] == '#' {
                            // Other corners match
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}

fn count_rotated_squares(grid: &Vec<Vec<char>>) -> usize {
    let mut count = 0;

    // Traverse row by row
    // Then column by column looking for top corners of rotated squares
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '#' {
                // Found candidate top corner
                println!("Found candidate top corner at ({}, {})", x, y);
                for dy in 1..grid.len()-y {
                    for dx in 0..x+1 {
                        if grid[y+dy][x-dx] == '#' {
                            println!("Found candidate bottom corner at ({}, {})", x-dx, y+dy);
                            // Found candidate bottom corner
                            // This also tells us the hypothetical square size/rotation
                            
                            // Corner clockwise from top/left corner
                            if x + dy >= grid[0].len() || y + dx >= grid.len() {
                                // The square would go out of bounds, so skip this candidate
                                println!("Clockwise corner out of bounds at ({}, {})", x+dy, y+dx);
                                continue;
                            } else if grid[y+dx][x+dy] != '#' {
                                // Clockwise corner isn't a tree
                                println!("Clockwise corner not a tree at ({}, {})", x+dy, y+dx);
                                continue;
                            }

                            // Corner counter-clockwise from bottom/left corner
                            if y+dy+dx >= grid.len() || x-dx+dy >= grid[0].len() {
                                // The square would go out of bounds, so skip this candidate
                                println!("Counter-clockwise corner out of bounds at ({}, {})", x-dx+dy, y+dy+dx);
                                continue;
                            } else if grid[y+dy+dx][x-dx+dy] != '#' {
                                // Counter-clockwise corner isn't a tree
                                println!("Counter-clockwise corner not a tree at ({}, {})", x-dx+dy, y+dy+dx);
                                continue;
                            }

                            println!("Found valid rotated square at ({}, {}) with size ({}, {})", x, y, dy, dx);
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}

pub fn part1() {
    println!("Running day 3 part 1");


    let inputs = vec![
        "day03-sample1.txt",
        "day03-sample2.txt",
        "day03-sample3.txt",
        "day03-sample4.txt",
        "day03-sample5.txt",
        "day03-sample6.txt",
        "day03-sample7.txt",
        "day03-sample8.txt",
        "day03-sample9.txt",
        "day03-sample10.txt",
        ];
    let paths = inputs.iter().map(|f| path::artifact_path(f)).collect::<Vec<String>>();
    let lines_vec = paths.iter().map(|p| file::read_file_lines(p).unwrap()).collect::<Vec<Vec<String>>>();

    for (i, lines) in lines_vec.iter().enumerate() {
        let grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
        let count = count_squares(&grid);
        println!("Sample {}: Number of trees encountered: {}", i + 1, count);
    }

    let lines = file::read_file_lines(&path::artifact_path("day03-input1.txt")).unwrap();
    let grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
    let count = count_squares(&grid);
    println!("Input 1: Number of trees encountered: {}", count);
}

pub fn part2() {
    println!("Running day 3 part 2");

    let inputs = vec![
        // "day03-sample11.txt",
        // "day03-sample12.txt",
        // "day03-sample13.txt",
        // "day03-sample14.txt",
        // "day03-sample15.txt",
        // "day03-sample16.txt",
        // "day03-sample17.txt",
        // "day03-sample18.txt",
        "day03-input1.txt",
        ];

    let paths = inputs.iter().map(|f| path::artifact_path(f)).collect::<Vec<String>>();
    let lines_vec = paths.iter().map(|p| file::read_file_lines(p).unwrap()).collect::<Vec<Vec<String>>>();

    for (i, lines) in lines_vec.iter().enumerate() {
        let grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
        let count = count_rotated_squares(&grid);
        println!("Sample {}: Number of trees encountered: {}", inputs[i], count);
    }
    // let file_path = path::artifact_path("day03-input2.txt");
    // let lines = file::read_file_lines(&file_path).unwrap();
    // let grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();

    // let counts = [
    //     count_squares(&grid),
    //     count_rotated_squares(&grid),
    //     count_squares(&grid),
    //     count_squares(&grid),
    //     count_squares(&grid),
    // ];
    // let product = counts.iter().product();
    // println!("Product of tree counts: {}", product);
}
