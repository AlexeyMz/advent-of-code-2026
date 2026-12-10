//! Day 6: Obscured Airfield
use core_lib::{get_data_path, MeasureElapsed};
use std::{collections::{HashMap, HashSet}, fs::read_to_string};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle06_test.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let graph = LightGraph::parse(&input)?;

    return Ok(());
}

fn advanced() -> Result<(), String> {
    // let input = read_to_string(get_data_path("input/puzzle06_test.txt"))
    //     .map_err(|_| format!("Failed to read puzzle input"))?;

    return Ok(());
}

struct LightGraph {
    nodes: HashMap<i32, HashSet<i32>>,
}

impl LightGraph {
    fn parse(input: &str) -> Result<LightGraph, String> {
        let mut nodes: HashMap<i32, HashSet<i32>> = HashMap::new();

        let mut add_edge = |from: i32, to: i32| {
            nodes.entry(from)
                    .and_modify(|e| { e.insert(to); })
                    .or_insert_with(|| {
                        let mut set = HashSet::new();
                        set.insert(to);
                        set
                    });
        };

        for line in input.lines() {
            if line.is_empty() {
                continue;
            }

            if let Some((node, others)) = line.split_once("-") {
                let node_id = node.parse::<i32>()
                    .map_err(|_| format!("Failed to parse light source: {line}"))?;
                let other_ids = others.split(",")
                    .map(|other| other.parse::<i32>())
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| format!("Failed to parse light targets: {line}"))?;
                
                for other_id in other_ids {
                    add_edge(node_id, other_id);
                    add_edge(other_id, node_id);
                }
            } else {
                return Err(format!("Invalid light node: {line}"));
            }
        }

        Ok(LightGraph { nodes })
    }
}
