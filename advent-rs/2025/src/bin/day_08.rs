use common::read_input_as_string;
use itertools::Itertools;
use std::collections::HashSet;

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct JunctionBox {
    x: i64,
    y: i64,
    z: i64,
}

impl TryFrom<&str> for JunctionBox {
    type Error = &'static str;

    fn try_from(line: &str) -> Result<Self, Self::Error> {
        let mut elems = line.split(',');
        let parse = |value: Option<&str>| {
            value
                .ok_or("missing")
                .and_then(|v| v.parse().map_err(|_| "parse"))
        };
        Ok(Self {
            x: parse(elems.next())?,
            y: parse(elems.next())?,
            z: parse(elems.next())?,
        })
    }
}

impl JunctionBox {
    fn dist2(&self, other: &Self) -> i64 {
        (self.x - other.x).pow(2) + (self.y - other.y).pow(2) + (self.z - other.z).pow(2)
    }
}

#[derive(Debug)]
struct Circuit(HashSet<JunctionBox>);

impl Circuit {
    fn connect(&mut self, other: Self) {
        self.0.extend(other.0);
    }
}

fn parse(input: &str) -> Vec<JunctionBox> {
    let mut junction_boxes = Vec::new();
    for line in input.split('\n') {
        if let Ok(junction_box) = line.trim().try_into() {
            junction_boxes.push(junction_box);
        }
    }

    junction_boxes
}

fn part1(junction_boxes: &[JunctionBox], num_connections: usize) -> u64 {
    let mut circuits: Vec<Circuit> = junction_boxes
        .iter()
        .copied()
        .map(|b| Circuit(HashSet::from([b])))
        .collect();

    let shortest_distances = junction_boxes
        .iter()
        .combinations(2)
        .map(|pair| (pair[0], pair[1]))
        .sorted_unstable_by_key(|(b1, b2)| b1.dist2(b2))
        .take(num_connections);

    for (b1, b2) in shortest_distances {
        // eprintln!("connecting: {b1:?} -> {b2:?}");

        let circuit1_index = circuits.iter().position(|c| c.0.contains(b1)).unwrap();
        let mut circuit1 = circuits.swap_remove(circuit1_index);

        if let Some(circuit2_index) = circuits.iter().position(|c| c.0.contains(b2)) {
            let circuit2 = circuits.swap_remove(circuit2_index);
            circuit1.connect(circuit2);
        }

        circuits.push(circuit1);
    }

    circuits
        .iter()
        .map(|c| c.0.len() as u64)
        .sorted()
        .rev()
        .take(3)
        .reduce(|acc, e| acc * e)
        .unwrap()
}

fn part2(junction_boxes: &[JunctionBox]) -> i64 {
    let mut circuits: Vec<Circuit> = junction_boxes
        .iter()
        .copied()
        .map(|b| Circuit(HashSet::from([b])))
        .collect();

    let shortest_distances = junction_boxes
        .iter()
        .combinations(2)
        .map(|pair| (pair[0], pair[1]))
        .sorted_unstable_by_key(|(b1, b2)| b1.dist2(b2));

    for (b1, b2) in shortest_distances {
        let circuit1_index = circuits.iter().position(|c| c.0.contains(b1)).unwrap();
        let mut circuit1 = circuits.swap_remove(circuit1_index);

        if let Some(circuit2_index) = circuits.iter().position(|c| c.0.contains(b2)) {
            let circuit2 = circuits.swap_remove(circuit2_index);
            circuit1.connect(circuit2);
        }

        circuits.push(circuit1);

        if circuits.len() == 1 {
            return b1.x * b2.x;
        }
    }

    unreachable!()
}

fn main() {
    let junction_boxes = parse(&read_input_as_string(2025, 8).unwrap());
    assert_eq!(part1(&junction_boxes, 1000), 352_584);
    assert_eq!(part2(&junction_boxes), 9_617_397_716);
}

#[cfg(test)]
mod tests {
    use super::{parse, part1, part2};

    const SAMPLE: &str = "\
        162,817,812
        57,618,57
        906,360,560
        592,479,940
        352,342,300
        466,668,158
        542,29,236
        431,825,988
        739,650,466
        52,470,668
        216,146,977
        819,987,18
        117,168,530
        805,96,715
        346,949,466
        970,615,88
        941,993,340
        862,61,35
        984,92,344
        425,690,689";

    #[test]
    fn test_part1() {
        let junction_boxes = parse(SAMPLE);
        assert_eq!(part1(&junction_boxes, 10), 40);
    }

    #[test]
    fn test_part2() {
        let junction_boxes = parse(SAMPLE);
        assert_eq!(part2(&junction_boxes), 25272);
    }
}
