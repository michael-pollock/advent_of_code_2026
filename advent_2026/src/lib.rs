pub mod days;

use std::fs;
use std::io;

pub fn run_day(day_num: u8) -> Result<String, String> {
    if !(day_num <= 12 && day_num >= 1) {
        return Err(format!("Day {} is out of range. Must be 1-12.", day_num));
    }

    // Automatically resolves to "inputs/day01.txt", "inputs/day02.txt", etc.
    let file_path = format!("inputs/day{:02}.txt", day_num);
    
    // Read the file contents (if you want tests to bypass disk I/O, pass `&contents` to the day functions!)
    let contents = read_input(&file_path)
        .map_err(|e| format!("Failed to read {}: {}", file_path, e))?;

    let output = match day_num {
        1 => days::day01::day_one(&contents),
        // Add 3..=12 here as you create them
        _ => return Err(format!("Day {} is not implemented yet.", day_num)),
    };

    Ok(output)
}

fn read_input(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)
}
