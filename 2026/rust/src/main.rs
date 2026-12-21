use std::env;

mod day01;
mod day02;
mod day03;

mod utils;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        let day = &args[1];
        match day.as_str() {
            "1a" => day01::part1(),
            "1b" => day01::part2(),
            "2a" => day02::part1(),
            "2b" => day02::part2(),
            "3a" => day03::part1(),
            "3b" => day03::part2(),
            _ => println!("I don't know how to run day {}", day),
        }
    } else {
        println!("What day should I run?");
    }
}
