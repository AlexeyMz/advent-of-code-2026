//! Day 3: Foggy Forest
use core_lib::{get_data_path, Grid, MeasureElapsed};
use std::{fs::read_to_string};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle03.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let grid = Grid::from_lines(
        &input.lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.into())
            .collect::<Vec<String>>()
    )?;

    let mut square_count = 0;
    for j in 0..grid.height() {
        for i in 0..grid.width() {
            if let Some('#') = grid.get((i, j)) {
                for i_next in (i + 1)..grid.width() {
                    let j_next = j + (i_next - i);
                    let corner_ne = grid.get((i_next, j));
                    let corner_sw = grid.get((i, j_next));
                    let corner_se = grid.get((i_next, j_next));
                    match (corner_ne, corner_sw, corner_se) {
                        (Some('#'), Some('#'), Some('#')) => {
                            square_count += 1;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    println!("Grid aligned square count = {square_count}");

    return Ok(());
}

fn advanced() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle03.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let grid = Grid::from_lines(
        &input.lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.into())
            .collect::<Vec<String>>()
    )?;

    let mut square_count = 0;
    for j in 0..grid.height() {
        for i in 0..grid.width() {
            if let Some('#') = grid.get((i, j)) {
                for i_next in (i + 1)..grid.width() {
                    for j_next in j..grid.height() {
                        let di = i_next - i;
                        let dj = j_next - j;
                        let corner_ne = grid.get((i_next, j_next));
                        let corner_sw = grid.get((i - dj, j + di));
                        let corner_se = grid.get((i - dj + di, j + di + dj));
                        match (corner_ne, corner_sw, corner_se) {
                            (Some('#'), Some('#'), Some('#')) => {
                                square_count += 1;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    println!("Grid unaligned square count = {square_count}");

    return Ok(());
}
