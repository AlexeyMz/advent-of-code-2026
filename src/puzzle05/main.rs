//! Day 5: Rhythmic Factory
use core_lib::{get_data_path, MeasureElapsed};
use std::{collections::HashSet, fs::read_to_string, mem::swap};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle05.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let input_line: String = input.lines().collect();
    let microwave = FancyMicrowave::parse(&input_line)?;

    let mut finder = ReachableFinder::new(&microwave);
    let max_presses = 3;
    finder.find_after_max_steps(0, max_presses);
    let total = finder.reachable_total();

    println!("Reachable total after max {max_presses} presses = {total}");

    return Ok(());
}

fn advanced() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle05.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let input_line: String = input.lines().collect();
    let microwave = FancyMicrowave::parse(&input_line)?;

    let mut finder = ReachableFinder::new(&microwave);
    finder.find_all(0);
    let total = finder.reachable_total();

    println!("Reachable total after any number of presses = {total}");

    return Ok(());
}

type Num = i32;

enum Button {
    Number(Num),
    Multiply(Num),
    Divide(Num),
    Replace(Num, Num),
    Octal,
    Backspace,
}

impl Button {
    fn compute(&self, initial: Num) -> Num {
        match &self {
            Self::Number(num) => {
                if initial == 0 { *num } else { initial * 10 + num }
            }
            Self::Multiply(num) => {
                initial * num
            }
            Self::Divide(num) => {
                initial / num
            }
            Self::Replace(from, to) => {
                let initial_str = initial.to_string();
                let replaced = initial_str.replace(&from.to_string(), &to.to_string());
                if let Ok(replaced_num) = replaced.parse::<Num>() {
                    replaced_num
                } else {
                    0
                }
            }
            Self::Octal => {
                let octal = format!("{initial:o}");
                if let Ok(octal_num) = octal.parse::<Num>() {
                    octal_num
                } else {
                    0
                }
            }
            Self::Backspace => {
                let mut initial_str = initial.to_string();
                initial_str.truncate(initial_str.len() - 1);
                if let Ok(result_num) = initial_str.parse::<Num>() {
                    result_num
                } else {
                    0
                }
            }
        }
    }
}

struct FancyMicrowave {
    buttons: Vec<Button>,
}

impl FancyMicrowave {
    fn parse(input: &str) -> Result<FancyMicrowave, String> {
        let mut buttons = vec![];
        for button in input.split(" ") {
            if button.is_empty() {
                /* skip */
            } else if button.starts_with("[") && button.ends_with("]") {
                let mut content = button.trim_prefix("[").trim_suffix("]");
                if content == "oct" {
                    buttons.push(Button::Octal);
                } else if content == "bksp" {
                    buttons.push(Button::Backspace);
                } else if content.starts_with("*") {
                    content = content.trim_prefix("*");
                    let num = content.parse::<Num>()
                        .map_err(|_| format!("Invalid mutiply button: {button}"))?;
                    buttons.push(Button::Multiply(num));
                } else if content.starts_with("/") {
                    content = content.trim_prefix("/");
                    let num = content.parse::<Num>()
                        .map_err(|_| format!("Invalid divide button: {button}"))?;
                    buttons.push(Button::Divide(num));
                } else if content.contains("->") {
                    if let Some((from, to)) = content.split_once("->") {
                        let from_num = from.parse::<Num>()
                            .map_err(|_| format!("Invalid replace from: {button}"))?;
                        let to_num = to.parse::<Num>()
                            .map_err(|_| format!("Invalid replace to: {button}"))?;
                        buttons.push(Button::Replace(from_num, to_num));
                    } else {
                        return Err(format!("Invalid replace button: {button}"));
                    }
                } else {
                    let num = content.parse::<Num>()
                        .map_err(|_| format!("Invalid number button: {button}"))?;
                    buttons.push(Button::Number(num));
                }
            } else {
                return Err(format!("Invalid button: {button}"));
            }
        }
        return Ok(FancyMicrowave { buttons });
    }
}

struct ReachableFinder<'a> {
    microwave: &'a FancyMicrowave,
    visited: HashSet<(Num, i32)>,
    reachable: HashSet<Num>,
}

impl ReachableFinder<'_> {
    fn new(microwave: &FancyMicrowave) -> ReachableFinder<'_> {
        return ReachableFinder {
            microwave,
            visited: HashSet::new(),
            reachable: HashSet::new(),
        };
    }

    fn find_after_max_steps(&mut self, initial: Num, max_steps: i32) {
        if max_steps <= 0 {
            return;
        }
        let key = (initial, max_steps);
        if self.visited.contains(&key) {
            return;
        }
        let next_steps = max_steps - 1;
        for button in self.microwave.buttons.iter() {
            let result = button.compute(initial);
            self.reachable.insert(result);
            self.find_after_max_steps(result, next_steps);
        }
    }

    fn find_all(&mut self, initial: Num) {
        let mut last = HashSet::new();
        last.insert(initial);

        let mut next = HashSet::new();

        loop {
            for &last_num in last.iter() {
                for button in self.microwave.buttons.iter() {
                    let result = button.compute(last_num);
                    if result <= 9999 && !self.reachable.contains(&result) {
                        self.reachable.insert(result);
                        next.insert(result);
                    }
                }
            }

            if next.is_empty() {
                break;
            } else {
                swap(&mut last, &mut next);
                next.clear();
            }
        }
    }

    fn reachable_total(&self) -> Num {
        let mut total = 0;
        for num in self.reachable.iter() {
            total += num
        }
        total
    }
}
