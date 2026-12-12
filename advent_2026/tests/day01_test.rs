use advent_2026::days::day01::day_one;

#[test]
fn test_day_one_returns_name() {
    let mock_input = "line 1/nline 2";
    let result = day_one(mock_input);
    assert_eq!(result, "day_one");
}