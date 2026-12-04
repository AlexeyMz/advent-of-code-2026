//! Day 1: Dusty Shed
use core_lib::{get_data_path, MeasureElapsed};
use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle01.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let ids = parse_ids(&input)?;
    let mut top_ids = order_ids_by_count(&ids);
    top_ids.drain(3..);

    let id_combo = top_ids.iter().fold(1, |acc, (id, _)| acc * id);
    println!("Top-3 ID combo is {id_combo}");

    return Ok(());
}

fn advanced() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle01.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let ids = parse_ids(&input)?;
    let mut top_ids = order_ids_by_count(&ids);
    top_ids.reverse();
    top_ids.drain(3..);

    let id_combo = top_ids.iter().fold(1, |acc, (id, _)| acc * id);
    println!("Last-3 ID combo is {id_combo}");

    return Ok(());
}

fn parse_ids(input: &str) -> Result<Vec<i32>, String> {
    return input.lines()
        .filter(|line| !line.is_empty())
        .map(|line|
            line.parse::<i32>().map_err(|_| format!("Invalid ID: {line}"))
        )
        .collect::<Result<Vec<i32>, _>>();
}

fn order_ids_by_count(ids: &[i32]) -> Vec<(i32, i32)> {
    let mut id_counts = HashMap::new();

    for &id in ids {
        id_counts.entry(id)
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }

    let mut top_ids: Vec<_> = id_counts.into_iter().collect();
    top_ids.sort_by_key(|(_, count)| -count);
    return top_ids;
}
