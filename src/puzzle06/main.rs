//! Day 6: Obscured Airfield
use core_lib::{get_data_path, MeasureElapsed};
use std::{collections::{HashMap, HashSet}, fs::{File, read_to_string}, io::{LineWriter, Write}, mem::swap};

fn main() {
    let mut time = MeasureElapsed::start();
    basic().unwrap();
    time.print_measured("[basic]");
    advanced_v1().unwrap();
    time.print_measured("[advanced v1]");
    advanced_v2().unwrap();
    time.print_measured("[advanced v2]");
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

    let onion = LightGraphOnion::compute(&graph);

    println!("Cental light IDs: {}", onion.central_node);

    return Ok(());
}

fn advanced_v1() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle06.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let graph = LightGraph::parse(&input)?;

    let onion = LightGraphOnion::compute(&graph);
    let system = PseudoradialSystem::new(&graph, &onion);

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

fn advanced_v2() -> Result<(), String> {
    let input = read_to_string(get_data_path("input/puzzle06.txt"))
        .map_err(|_| format!("Failed to read puzzle input"))?;

    let graph = LightGraph::parse(&input)?;
    let plane = LightGraphPlane::compute(&graph);

    let id1_xy = *plane.positions.get(&1).unwrap();
    let id2_xy = *plane.positions.get(&2).unwrap();
    let id3_xy = *plane.positions.get(&3).unwrap();
    let id2026_xy = *plane.positions.get(&2026).unwrap();

    println!("ID 1, 2, 3 raw coords: {id1_xy:?}, {id2_xy:?}, {id3_xy:?}");
    println!("ID 2026 raw coords: {id2026_xy:?}");
    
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

    Ok(())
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

    fn nodes_with_n_connections(&self, n: usize) -> impl Iterator<Item = i32> {
        self.nodes.iter().filter_map(move |(node, others)| {
            if others.len() == n { Some(*node) } else { None }
        })
    }

    fn sibling_pairs(&self, node_main: i32, node_orthogonal: i32) -> impl Iterator<Item = (i32, i32)> {
        self.get_connected(node_main)
            .filter(move |other_main| *other_main != node_orthogonal)
            .flat_map(move |other_main| {
                self.shared_nodes(other_main, node_orthogonal)
                    .map(move |other_orthogonal| (other_main, other_orthogonal))
            })
    }

    fn shared_nodes(&self, node_a: i32, node_b: i32) -> impl Iterator<Item = i32> {
        self.get_connected(node_a)
            .flat_map(move |other_a| {
                self.get_connected(node_b)
                    .filter(move |other_b| other_a == *other_b)
            })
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

struct LightGraphOnion {
    layers: HashMap<i32, i32>,
    central_layer: i32,
    central_node: i32,
}

impl LightGraphOnion {
    fn compute(graph: &LightGraph) -> LightGraphOnion {
        let corners: Vec<_> = graph.nodes_with_n_connections(2).collect();
        let sides: Vec<_> = graph.nodes_with_n_connections(3).collect();

        let mut layers = HashMap::new();
        let mut layer = 0;

        let mut visited = HashSet::from_iter(corners);
        for side in sides {
            visited.insert(side);
        }

        for border in visited.iter() {
            layers.insert(*border, layer);
        }

        let mut previous = visited.clone();
        let mut next = HashSet::new();
        loop {
            for node in previous.iter() {
                for other in graph.get_connected(*node) {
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

        if let Some(central_node) = LightGraphOnion::find_center(&layers, layer) {
            LightGraphOnion {
                layers,
                central_layer: layer,
                central_node,
            }
        } else {
            panic!("Failed to find cental node from on central layer {layer}")
        }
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
}

struct PseudoradialSystem<'a> {
    onion: &'a LightGraphOnion,
    origin_rays: Vec<(i32, i32)>,
}

impl<'a> PseudoradialSystem<'a> {
    fn new(
        graph: &LightGraph,
        onion: &'a LightGraphOnion
    ) -> PseudoradialSystem<'a> {
        let mut origin_rays = vec![];
        let mut node = onion.central_node;
        let mut follower = graph.get_connected(node).min().unwrap();
        origin_rays.push((node, follower));
        let mut layer = onion.central_layer;
        'next_layer: loop {
            let mut connected: Vec<_> = graph.get_connected(node).collect();
            connected.sort();
            for neighbor in connected {
                if neighbor == follower {
                    continue;
                }
                let neighbor_layer = onion.layers.get(&neighbor).unwrap();
                let found_follower = graph
                    .shared_nodes(neighbor, follower)
                    .filter(|n| *n != node)
                    .min();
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
        PseudoradialSystem { onion, origin_rays }
    }

    fn coordinates_of(&self, graph: &LightGraph, node: i32) -> (i32, i32) {
        if node == self.onion.central_node {
            return (self.onion.central_layer, 0);
        }
        let layer = *self.onion.layers.get(&node).unwrap();
        let (initial_origin, mut follower) = self.origin_rays[layer as usize];
        let mut origin = initial_origin;
        let mut index = 0;
        'next_at_layer: while index == 0 || origin != initial_origin {
            if node == origin {
                return (layer, index);
            }
            for other in graph.get_connected(origin) {
                let other_layer = *self.onion.layers.get(&other).unwrap();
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
        let full_length = self.onion.central_layer * 2 + 1;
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

struct LightGraphPlane {
    positions: HashMap<i32, (i32, i32)>,
}

impl LightGraphPlane {
    fn compute(graph: &LightGraph) -> LightGraphPlane {
        let min_corner = graph.nodes_with_n_connections(2).min().unwrap();
        let mut visited = HashSet::new();
        let mut row_start = (
            min_corner,
            graph.get_connected(min_corner).min().unwrap()
        );
        let mut j = 0;
        let mut i = 0;
        let mut positions = HashMap::new();
        loop {
            // eprint!("[[Row {j}: ");
            let mut cursor = row_start;
            loop {
                // eprint!("{i}:{cursor:?} ");
                positions.insert(cursor.0, (i, j));
                positions.insert(cursor.1, (i, j + 1));
                visited.insert(cursor.0);
                let found_cursor = graph.sibling_pairs(cursor.0, cursor.1)
                    .filter(|(main, orthogonal)| {
                        !visited.contains(main) && !visited.contains(orthogonal)
                    })
                    .min();
                if let Some(next_cursor) = found_cursor {
                    i += 1;
                    cursor = next_cursor;
                } else {
                    // eprintln!("]]");
                    break;
                }
            }

            let found_orthogonal = graph.get_connected(row_start.1)
                .filter(|n| !positions.contains_key(n))
                .min();
            if let Some(next_orthogonal) = found_orthogonal {
                row_start = (row_start.1, next_orthogonal);
                j += 1;
                i = 0;
            } else {
                break;
            }
        }

        LightGraphPlane { positions }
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
