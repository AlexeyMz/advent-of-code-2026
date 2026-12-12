//! Day 6: Obscured Airfield
use core_lib::{get_data_path, MeasureElapsed};
use std::{collections::{HashMap, HashSet}, fs::{File, read_to_string}, io::{LineWriter, Write}, mem::swap};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced().unwrap();
    time.print_measured("[advanced]");
}

fn basic() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle06.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let graph = LightGraph::parse(&input)?;

    graph
        .write_as_turtle(&mut LineWriter::new(
            File::create(get_data_path("output/puzzle06_graph.ttl"))
                .map_err(|_| "Failed to create output file for graph")?
        ))
        .map_err(|_| "Failed to write output file for graph")?;

    let (layers, central_layer) = graph.find_layers();
    let center_id = LightGraph::find_center(&layers, central_layer).unwrap();

    println!("Cental light IDs: {center_id}");

    return Ok(());
}

fn advanced() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle06.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let graph = LightGraph::parse(&input)?;

    let (layers, central_layer) = graph.find_layers();
    let central_node = LightGraph::find_center(&layers, central_layer).unwrap();
    let system = PseudoradialSystem::new(
        &graph,
        &layers,
        central_layer,
        central_node
    );

    let origin_rays_str = system.origin_rays.iter()
        .map(|r| format!("{}->{}", r.0, r.1))
        .collect::<Vec<_>>()
        .join(" ");
    println!("Origin rays: {origin_rays_str}");

    let id1_radial = system.coordinates_of(&graph, 1);
    let id2_radial = system.coordinates_of(&graph, 2);
    let id3_radial = system.coordinates_of(&graph, 3);
    let id2026_radial = system.coordinates_of(&graph, 2026);

    println!("ID 1, 2, 3 radial coords: {id1_radial:?}, {id2_radial:?}, {id3_radial:?}");
    println!("ID 2026 radial coords: {id2026_radial:?}");

    let id1_xy = system.radial_into_xy(id1_radial);
    let id2_xy = system.radial_into_xy(id2_radial);
    let id3_xy = system.radial_into_xy(id3_radial);
    let id2026_xy = system.radial_into_xy(id2026_radial);

    println!("ID 1, 2, 3 xy coords: {id1_xy:?}, {id2_xy:?}, {id3_xy:?}");
    println!("ID 2026 xy coords: {id2026_xy:?}");

    let e1 = (47, 30);
    let e2 = (29, 59);
    let e3 = (56, 35);
    for variant in 0..8 {
        let (x1, y1) = xy_rotate(id1_xy, variant);
        let (x2, y2) = xy_rotate(id2_xy, variant);
        let (x3, y3) = xy_rotate(id3_xy, variant);
        let id2026_p = xy_rotate(id2026_xy, variant);

        if (x1 - x2, y1 - y2) == (e1.0 - e2.0, e1.1 - e2.1)
            && (x2 - x3, y2 - y3) == (e2.0 - e3.0, e2.1 - e3.1)
            && (x1 - x3, y1 - y3) == (e1.0 - e3.0, e1.1 - e3.1)
        {
            let x2026 = id2026_p.0 - x1 + e1.0;
            let y2026 = id2026_p.1 - y1 + e1.1;
            println!("Found transformed ID 2026 coords: ({x2026}, {y2026}) at variant {variant}");
        }
    }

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

    fn get_connected(&self, node: i32) -> impl Iterator<Item = i32> {
        self.nodes.get(&node).into_iter().flat_map(|others| others.iter().copied())
    }

    fn find_shared_node(&self, node_a: i32, node_b: i32, node_exclude: i32) -> Option<i32> {
        for other_a in self.get_connected(node_a) {
            if other_a == node_exclude {
                continue;
            }
            for other_b in self.get_connected(node_b) {
                if other_a == other_b {
                    return Some(other_a);
                }
            }
        }
        None
    }

    fn find_layers(&self) -> (HashMap<i32, i32>, i32) {
        let mut nodes_by_edge_count: HashMap<usize, HashSet<i32>> = HashMap::new();
        for (from, to) in self.nodes.iter() {
            nodes_by_edge_count.entry(to.len())
                .and_modify(|e| { e.insert(*from); })
                .or_insert_with(|| HashSet::from_iter([*from]));
        }

        let mut layers = HashMap::new();
        let mut layer = 0;

        match (nodes_by_edge_count.get(&2), nodes_by_edge_count.get(&3)) {
            (Some(corners), Some(sides)) => {
                let mut visited = corners.clone();
                for side in sides {
                    visited.insert(*side);
                }

                for border in visited.iter() {
                    layers.insert(*border, layer);
                }

                let mut previous = visited.clone();
                let mut next = HashSet::new();
                loop {
                    for node in previous.iter() {
                        for other in self.get_connected(*node) {
                            if !visited.contains(&other) {
                                next.insert(other);
                            }
                        }
                    }

                    if next.is_empty() {
                        break;
                    }

                    layer += 1;
                    for next_id in next.iter() {
                        visited.insert(*next_id);
                        layers.insert(*next_id, layer);
                    }

                    swap(&mut next, &mut previous);
                    next.clear();
                }
            }
            _ => {}
        }

        (layers, layer)
    }

    fn find_center(
        layers: &HashMap<i32, i32>,
        central_layer: i32
    ) -> Option<i32> {
        for (node, layer) in layers.iter() {
            if *layer == central_layer {
                return Some(*node);
            }
        }
        None
    }

    fn write_as_turtle(&self, writer: &mut impl Write) -> Result<(), std::io::Error> {
        let mut ids: Vec<_> = self.nodes.keys().collect();
        ids.sort();
        for from in ids {
            writeln!(writer, "<urn:aoc2026:node:{from}> a <urn:aoc2026:Light>.")?;
            let mut connected: Vec<_> = self.get_connected(*from)
                .filter(|id| id >= from)
                .collect();
            connected.sort();
            for to in connected {
                writeln!(
                    writer,
                    "<urn:aoc2026:node:{from}> <urn:aoc2026:wire> <urn:aoc2026:node:{to}>."
                )?;
            }
        }
        Ok(())
    }
}

struct PseudoradialSystem {
    layers: HashMap<i32, i32>,
    central_layer: i32,
    central_node: i32,
    origin_rays: Vec<(i32, i32)>
}

impl PseudoradialSystem {
    fn new(
        graph: &LightGraph,
        layers: &HashMap<i32, i32>,
        central_layer: i32,
        central_node: i32
    ) -> PseudoradialSystem {
        let mut origin_rays = vec![];
        let mut node = central_node;
        let mut follower = graph.get_connected(node).min().unwrap();
        origin_rays.push((node, follower));
        let mut layer = central_layer;
        'next_layer: loop {
            let mut connected: Vec<_> = graph.get_connected(node).collect();
            connected.sort();
            for neighbor in connected {
                if neighbor == follower {
                    continue;
                }
                let neighbor_layer = layers.get(&neighbor).unwrap();
                let found_follower = graph.find_shared_node(
                    neighbor,
                    follower,
                    node
                );
                if *neighbor_layer == layer - 1 && let Some(neighbor_follower) = found_follower {
                    origin_rays.push((neighbor, neighbor_follower));
                    node = neighbor;
                    follower = neighbor_follower;
                    layer = *neighbor_layer;
                    continue 'next_layer;
                }
            }
            break;
        }

        origin_rays.reverse();
        PseudoradialSystem {
            layers: layers.clone(),
            central_node,
            central_layer,
            origin_rays,
        }
    }

    fn coordinates_of(&self, graph: &LightGraph, node: i32) -> (i32, i32) {
        if node == self.central_node {
            return (self.central_layer, 0);
        }
        let layer = *self.layers.get(&node).unwrap();
        let (initial_origin, mut follower) = self.origin_rays[layer as usize];
        let mut origin = initial_origin;
        let mut index = 0;
        'next_at_layer: while index == 0 || origin != initial_origin {
            if node == origin {
                return (layer, index);
            }
            for other in graph.get_connected(origin) {
                let other_layer = *self.layers.get(&other).unwrap();
                if other_layer == layer && other != follower {
                    follower = origin;
                    origin = other;
                    index += 1;
                    continue 'next_at_layer;
                }
            }
            panic!("Failed to find next node for {origin} at layer {layer}");
        }
        panic!("Failed to find node {node} at layer {layer}");
    }

    fn radial_into_xy(&self, radial_coords: (i32, i32)) -> (i32, i32) {
        let (layer, index) = radial_coords;
        let full_length = self.central_layer * 2 + 1;
        let side_length = full_length - layer * 2;
        let found_side = (index + side_length / 2).div_euclid(side_length - 1);
        let side_offset = (index + side_length / 2).rem_euclid(side_length - 1);
        let end_postion = full_length - 1;
        match found_side {
            1 => (end_postion - layer, layer + side_offset),
            2 => (end_postion - (layer + side_offset), end_postion - layer),
            3 => (layer, end_postion - (layer + side_offset)),
            _ => (layer + side_offset, layer),
        }
    }
}

fn xy_rotate(xy: (i32, i32), variant: usize) -> (i32, i32) {
    let rotations = variant.rem_euclid(4);
    let mut p = xy;
    for _ in 0..rotations {
        p = (-p.1, p.0)
    }
    if variant >= 4 {
        p = (-p.0, p.1)
    }
    p
}
