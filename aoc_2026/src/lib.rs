use aoc_shared::{DayNum, DaySolver, PuzzleOutput};

mod day_01;

pub fn solve(day: DayNum) -> PuzzleOutput {
    match day {
        1 => day_01::Day01.solve("test"),
        _ => PuzzleOutput {
            part_1: "".to_string(),
            part_2: "".to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
