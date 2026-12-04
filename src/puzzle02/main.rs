//! Day 2: Fulminating Farmland
use core_lib::{get_data_path, MeasureElapsed};
use std::{fs::read_to_string};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle02.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let program = input.lines().nth(0)
        .ok_or("Failed to find program line")?;

    let mut start: i32 = 0;
    let mut distance: i32 = 0;
    for ch in program.chars() {
        if let Some(end_index) = "roygbv".find(ch) {
            let end = end_index as i32;
            distance += end - start;
            if start >= end {
                distance += 6;
            }
            start = end;
        }
    }

    println!("Total robot distance = {distance}");

    return Ok(());
}

fn advanced() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle02.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let program = input.lines().nth(0)
        .ok_or("Failed to find program line")?;

    let colors: Vec<_> = "roygbv".chars().collect();
    let mut color_count = vec![0; colors.len()];
    for ch in program.chars() {
        if let Some(end_index) = "roygbv".find(ch) && end_index < color_count.len() {
            color_count[end_index] += 1;
        }
    }

    let mut start: i32 = 0;
    let mut distance: i32 = 0;
    let mut rearranged_program = String::new();
    'next: loop {
        for i in 0..colors.len() {
            let mut end = start - (i as i32);
            if end < 0 {
                end += 6;
            }
            if color_count[end as usize] > 0 {
                color_count[end as usize] -= 1;
                distance += end - start;
                if start >= end {
                    distance += 6;
                }
                start = end;
                rearranged_program.push(colors[end as usize]);
                continue 'next;
            }
        }
        break;
    }

    println!("Max robot distance = {distance} with rearranged program: {rearranged_program}");

    return Ok(());
}
