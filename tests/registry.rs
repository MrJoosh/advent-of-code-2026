use aoc2026::{run, solution::Part};

#[test]
fn all_25_days_are_registered() {
    for day in 1..=25u8 {
        let message = run(day, Part::One, "").unwrap_err().to_string();
        assert!(
            !message.contains("no solution for day"),
            "day {day} is missing from the registry: {message}"
        );
    }
}

#[test]
fn out_of_range_days_are_rejected() {
    assert!(run(0, Part::One, "").is_err());
    assert!(run(26, Part::Two, "").is_err());
}
