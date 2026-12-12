pub mod days;

pub fn run_day(day_num: u8) -> Result<String, String> {
    if !(day_num <= 12 && day_num >= 1) {
        return Err(format!("Day {} is out of range. Must be 1-12.", day_num));
    }

    let output = match day_num {
        1 => days::day01::day_one("inputs/day01.txt"),
        _ => return Err(format!("Day {} is not implemented yet.", day_num)),
    };

    Ok(output)
}
