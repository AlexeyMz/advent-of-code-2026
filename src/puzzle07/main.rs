//! Day 7: Lava Flows
use core_lib::{get_data_path, MeasureElapsed};
use regex::Regex;
use std::{collections::HashMap, fs::{File, read_to_string}, io::{self, LineWriter, Write}};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle07.txt"))
        .map_err(|_| "Failed to read puzzle input".to_string())?;

    let instruction = LocationIntruction::parse(&input)?;

    instruction
        .write_as_turtle(&mut LineWriter::new(
            File::create(get_data_path("output/puzzle07_defs_graph.ttl"))
                .map_err(|_| "Failed to create output file for definitions graph")?
        ))
        .map_err(|_| "Failed to write output file for definitions graph")?;

    let found = instruction.compute("SHOVEL").unwrap();

    println!("Shovel is located at {},{}", found.0, found.1);

    Ok(())
}

fn advanced() -> Result<(), String> {
    // let input = read_to_string(get_data_path("input/puzzle07_test.txt"))
    //     .map_err(|_| "Failed to read puzzle input".to_string())?;

    Ok(())
}

struct LocationIntruction {
    defs: HashMap<String, LocationExpr>,
}

enum LocationExpr {
    AtAbsolute((i32, i32)),
    RelativeFrom((i32, i32), String),
    Between(String, String),
}

impl LocationIntruction {
    fn parse(input: &str) -> Result<LocationIntruction, String> {
        let regex_at_absolute = Regex::new(
            r"^([A-Z]+) is at (\d+),(\d+)$"
        ).map_err(|_| "Failed to construct Regex for AtAbsolute")?;

        let regex_relative_from = Regex::new(
            r"^([A-Z]+) is (?:\+(\d+)|(-\d+)),(?:\+(\d+)|(-\d+)) from ([A-Z]+)$"
        ).map_err(|_| "Failed to construct Regex for RelativeFrom")?;

        let regex_between = Regex::new(
            r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$"
        ).map_err(|_| "Failed to construct Regex for Between")?;

        let mut defs = HashMap::new();
        for line in input.lines() {
            if let Some(captures) = regex_at_absolute.captures(line) {
                let (_, [name, x, y]) = captures.extract();
                let point = (
                    x.parse::<i32>().map_err(|_| format!("Invalid instruction: {line}"))?,
                    y.parse::<i32>().map_err(|_| format!("Invalid instruction: {line}"))?
                );
                defs.insert(name.to_owned(), LocationExpr::AtAbsolute(point));
            } else if let Some(captures) = regex_relative_from.captures(line) {
                let (_, [name, x, y, other]) = captures.extract();
                let vector = (
                    x.parse::<i32>().map_err(|_| format!("Invalid instruction: {line}"))?,
                    y.parse::<i32>().map_err(|_| format!("Invalid instruction: {line}"))?
                );
                defs.insert(name.to_owned(), LocationExpr::RelativeFrom(vector, other.to_owned()));
            } else if let Some(captures) = regex_between.captures(line) {
                let (_, [name, first, second]) = captures.extract();
                defs.insert(name.to_owned(), LocationExpr::Between(first.to_owned(), second.to_owned()));
            }
        }
        Ok(LocationIntruction { defs })
    }

    fn compute(&self, name: &str) -> Option<(i32, i32)> {
        let expr = self.defs.get(name)?;
        match expr {
            LocationExpr::AtAbsolute(v) => Some(*v),
            LocationExpr::RelativeFrom((dx, dy), other) => {
                self.compute(other).map(|(x, y)| (x + dx, y + dy))
            },
            LocationExpr::Between(first, second) => {
                self.compute(first).and_then(|(x1, y1)| {
                    self.compute(second)
                        .map(|(x2, y2)| ((x1 + x2) / 2, (y1 + y2) / 2))
                })
            }
        }
    }

    fn write_as_turtle(&self, writer: &mut impl Write) -> Result<(), io::Error> {
        let mut ids: Vec<_> = self.defs.keys().collect();
        ids.sort();
        for id in ids {
            if let Some(expr) = self.defs.get(id) {
                match expr {
                    LocationExpr::AtAbsolute((x, y)) => {
                        writeln!(
                            writer,
                            "<urn:aoc2026:location:{id}> a <urn:aoc2026:Location>, <urn:aoc2026:Absolute>;"
                        )?;
                        writeln!(writer, "  <urn:aoc2026:absoluteCoordinates> \"{},{}\".", x, y)?;
                    }
                    LocationExpr::RelativeFrom((dx, dy), other) => {
                        writeln!(
                            writer,
                            "<urn:aoc2026:location:{id}> a <urn:aoc2026:Location>, <urn:aoc2026:RelativeFrom>;"
                        )?;
                        writeln!(writer, "  <urn:aoc2026:relativeCoordinates> \"{},{}\";", dx, dy)?;
                        writeln!(writer, "  <urn:aoc2026:relativeFrom> <urn:aoc2026:location:{other}>.")?;
                        writeln!(
                            writer,
                            "<< <urn:aoc2026:location:{id}> <urn:aoc2026:relativeFrom> <urn:aoc2026:location:{other}> >> <urn:aoc2026:by> \"{},{}\".",
                            dx, dy
                        )?;
                    }
                    LocationExpr::Between(first, second) => {
                        writeln!(
                            writer,
                            "<urn:aoc2026:location:{id}> a <urn:aoc2026:Location>, <urn:aoc2026:Between>;"
                        )?;
                        writeln!(writer, "  <urn:aoc2026:between> <urn:aoc2026:location:{first}>;")?;
                        writeln!(writer, "  <urn:aoc2026:between> <urn:aoc2026:location:{second}>.")?;
                        writeln!(
                            writer,
                            "<< <urn:aoc2026:location:{id}> <urn:aoc2026:between> <urn:aoc2026:location:{first}> >> <urn:aoc2026:order> \"1\"."
                        )?;
                        writeln!(
                            writer,
                            "<< <urn:aoc2026:location:{id}> <urn:aoc2026:between> <urn:aoc2026:location:{second}> >> <urn:aoc2026:order> \"2\"."
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}
