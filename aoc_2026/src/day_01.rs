use aoc_shared::{DaySolver, PuzzleOutput};

pub struct Day01;

// let input_path = "./aoc_2026/src/inputs/day01.txt".to_string();

impl DaySolver for Day01 {
    fn solve(&self, input: &str) -> PuzzleOutput {
        PuzzleOutput {
            part_1: self.part_1(input),
            part_2: self.part_2(input),
        }
    }
    fn part_1(&self, input: &str) -> String {
        "test".to_string()
    }
    fn part_2(&self, input: &str) -> String {
        "test2".to_string()
    }
}
