use aoc_2026::solve;
use aoc_shared::{DayNum, YearNum};
use iced::{
    widget::{button, column, row, text},
    Element,
};

#[derive(Default, PartialEq, Eq)]
enum ErrorMessage {
    #[default]
    NoError,
    InvalidYear,
    InvalidDay,
    NoYearSelected,
    NoDaySelected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Year {
    year_num: YearNum,
    days: Vec<DayNum>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
struct Selection {
    day_num: Option<DayNum>,
    year_num: Option<YearNum>,
    day_solution: Option<String>,
}

#[derive(Default)]
struct App {
    years: Vec<Year>,
    selection: Selection,
    error: ErrorMessage,
}

#[derive(Debug, Clone)]
enum Message {
    YearSelected(YearNum),
    DaySelected(DayNum),
    Solve,
}

impl App {
    fn boot() -> Self {
        Self {
            years: vec![
                Year {
                    year_num: 2025,
                    days: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
                },
                Year {
                    year_num: 2026,
                    days: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
                },
            ],
            selection: Selection::default(),
            error: ErrorMessage::default(),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::YearSelected(year_num) => {
                self.error = ErrorMessage::NoError;
                self.selection.day_num = None;
                self.selection.day_solution = None;

                if let Some(year_selection) = self.years.iter().find(|&y| year_num == y.year_num) {
                    self.selection.year_num = Some(year_selection.year_num);
                } else {
                    self.error = ErrorMessage::InvalidYear;
                }
            }
            Message::DaySelected(day_num) => {
                // Check year_num set
                let Some(year_num) = self.selection.year_num else {
                    self.error = ErrorMessage::NoYearSelected;
                    return;
                };

                self.error = ErrorMessage::NoError;
                self.selection.day_solution = None;

                // Find Year ref
                let Some(found_year) = self.years.iter().find(|&y| year_num == y.year_num) else {
                    self.error = ErrorMessage::InvalidYear;
                    return;
                };

                // Check day exists in year
                if found_year.days.contains(&day_num) {
                    self.selection.day_num = Some(day_num);
                } else {
                    self.error = ErrorMessage::InvalidDay;
                }
            }
            Message::Solve => {
                // Check year_num set
                let Some(year_num) = self.selection.year_num else {
                    self.error = ErrorMessage::NoYearSelected;
                    return;
                };

                let Some(day_num) = self.selection.day_num else {
                    self.error = ErrorMessage::NoDaySelected;
                    return;
                };

                self.error = ErrorMessage::NoError;
                self.selection.day_solution = None;

                // Find Year ref
                let Some(found_year) = self.years.iter().find(|&y| year_num == y.year_num) else {
                    self.error = ErrorMessage::InvalidYear;
                    return;
                };

                // Check day exists in year
                if found_year.days.contains(&day_num) {
                    println!("Solve pressed on year {year_num}, day {day_num}");
                    let answer = solve(day_num);
                    println!("Answer: {answer:?}")
                } else {
                    self.error = ErrorMessage::InvalidDay;
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        // Build years
        let year_row = row(self.years.iter().map(|year| {
            button(text(year.year_num.to_string()))
                .on_press(Message::YearSelected(year.year_num))
                .into()
        }));

        let selected_year = self
            .selection
            .year_num
            .and_then(|n| self.years.iter().find(|year| year.year_num == n));

        // Build days in year selected
        let day_row = match selected_year {
            Some(year) => row(year.days.iter().map(|day| {
                button(text(day.to_string()))
                    .on_press(Message::DaySelected(*day))
                    .into()
            })),
            None => row![],
        };

        let solve = button("Solve").on_press(Message::Solve);

        // The number
        let solution_text = text(self.selection.day_solution.as_deref().unwrap_or(""));

        // The layout
        let interface = column![year_row, day_row, solve, solution_text];

        interface.into()
    }
}

pub fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view).run()
}

#[cfg(test)]
mod tests {
    use super::*;
}
