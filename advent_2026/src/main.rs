use std::env;
use std::process;
use advent_2026::run_day;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <day_num (1-12)>");
        process::exit(1);
    }

    let day_num: u8 = args[1].parse().unwrap_or_else(|_| {
        eprintln!("Error: Please provide a calid number between 1 and 12.");
        process::exit(1);
    });

    match run_day(day_num) {
        Ok(result) => println!("Day {} Result: {}", day_num, result),
        Err(e) => {
            eprintln!("Error running day {}, {}", day_num, e);
            process::exit(1);
        }
    }
}
