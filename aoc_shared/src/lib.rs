use std::{fs, io::ErrorKind};

pub type YearNum = u16;
pub type DayNum = u8;

pub enum AOCErrors {
    InputFileMissing,
    InvalidInputPath,
    UnknownError,
}

#[derive(Debug)]
pub struct PuzzleOutput {
    pub part_1: String,
    pub part_2: String,
}

pub trait DaySolver {
    fn solve(&self, input: &str) -> PuzzleOutput;
    fn part_1(&self, input: &str) -> String;
    fn part_2(&self, input: &str) -> String;
}

pub fn load_input(path: &str) -> Result<String, AOCErrors> {
    if path == "" {
        return Err(AOCErrors::InvalidInputPath);
    }

    let file = fs::read_to_string(path);

    match file {
        Ok(contents) => return Ok(contents),
        Err(e) => match e.kind() {
            ErrorKind::NotFound => return Err(AOCErrors::InputFileMissing),
            other => {
                println!("Unknown error when loading input. Path: {path}, Err: {other:?}");
                return Err(AOCErrors::UnknownError);
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
