//! Day 4: Perilous Pier
use core_lib::{get_data_path, MeasureElapsed};
use std::{fs::{File, read_to_string}, io::{LineWriter, Write}};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle04.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let barcodes: Vec<_> = input.lines()
        .filter(|line| !line.is_empty())
        .collect();

    let mut writer = LineWriter::new(
        File::create(get_data_path("output/puzzle04_masks.txt"))
            .map_err(|_| "Failed to create output file for masks")?
    );

    let mut total_instuctions = 0;
    for barcode in barcodes {
        'next_mask: for mask_size in 1..=barcode.len() {
            if mask_size == barcode.len() {
                writeln!(writer, "Barcode = {barcode}, mask is same")
                    .map_err(|_| "Failed to write mask")?;
                total_instuctions += mask_size;
                break;
            }
            let mut mask = vec!['?'; mask_size];
            for (i, ch) in barcode.char_indices() {
                let j = i % mask_size;
                match (mask[j], ch) {
                    ('?', '?') => {/* ok */}
                    (_, '?') => {/* ok */}
                    ('?', actual_ch) => {
                        mask[j] = actual_ch;
                    }
                    (mask_ch, actual_ch) => {
                        if mask_ch != actual_ch {
                            continue 'next_mask;
                        }
                    }
                }
            }
            let mask_str: String = mask.into_iter().collect();
            writeln!(writer, "Barcode = {barcode}, mask = {mask_str}")
                .map_err(|_| "Failed to write mask")?;
            total_instuctions += mask_size;
            break;
        }
    }

    println!("Total print instuctions = {total_instuctions}");

    return Ok(());
}

fn advanced() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle04.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let barcode: String = input.lines().collect();

    let mut found_mask: Option<String> = None;
    'next_mask: for mask_size in 1..=barcode.len() {
        if mask_size == barcode.len() {
            found_mask = Some(barcode.into());
            break;
        }
        let mut mask = vec!['?'; mask_size];
        for (i, ch) in barcode.char_indices() {
            let j = i % mask_size;
            match (mask[j], ch) {
                ('?', '?') => {/* ok */}
                (_, '?') => {/* ok */}
                ('?', actual_ch) => {
                    mask[j] = actual_ch;
                }
                (mask_ch, actual_ch) => {
                    if mask_ch != actual_ch {
                        continue 'next_mask;
                    }
                }
            }
        }
        found_mask = Some(mask.into_iter().collect());
        break;
    }

    if let Some(mask) = found_mask {
        let mut writer = LineWriter::new(
            File::create(get_data_path("output/puzzle04_total_mask.txt"))
                .map_err(|_| "Failed to create output file for total mask")?
        );
        writeln!(writer, "{mask}")
            .map_err(|_| "Failed to write total mask")?;
        let mask_size = mask.len();
        println!("Total print instuctions = {mask_size}");
    } else {
        println!("Failed to find mask");
    }

    return Ok(());
}
