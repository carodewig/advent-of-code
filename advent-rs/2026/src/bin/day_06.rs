//! Obscured Airfield

use common::{read_input_as_string, Location, Step};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

type ID = usize;

#[derive(Debug, Default)]
struct ConnectionMap(HashMap<ID, HashSet<ID>>);

impl<S: AsRef<str>> From<S> for ConnectionMap {
    fn from(manual: S) -> Self {
        let mut map = Self::default();
        for line in manual.as_ref().lines() {
            let elems: Vec<_> = line.trim().split('-').collect();

            let id = elems[0].parse().unwrap();
            for connecting_id_str in elems[1].split(',') {
                let connecting_id = connecting_id_str.parse().unwrap();
                map.connect(id, connecting_id);
            }
        }

        map
    }
}

impl ConnectionMap {
    fn connect(&mut self, id1: ID, id2: ID) {
        self.connect_one_way(id1, id2);
        self.connect_one_way(id2, id1);
    }

    fn connect_one_way(&mut self, id1: ID, id2: ID) {
        self.0.entry(id1).or_default().insert(id2);
    }

    fn corners(&self) -> Vec<ID> {
        self.0
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .map(|(id, _)| *id)
            .collect()
    }

    // NB: BFS so that we reach elements in the fewest number of steps possible
    fn reachable_in_exactly_n_steps(&self, start_id: ID, steps: usize) -> HashSet<ID> {
        let mut visited: HashMap<ID, usize> = HashMap::default();

        #[derive(Eq, PartialEq)]
        struct ToVisit {
            id: ID,
            steps_remaining: usize,
        }

        impl Ord for ToVisit {
            fn cmp(&self, other: &Self) -> Ordering {
                self.steps_remaining.cmp(&other.steps_remaining)
            }
        }
        impl PartialOrd for ToVisit {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut to_visit = BinaryHeap::default();
        to_visit.push(ToVisit {
            id: start_id,
            steps_remaining: steps,
        });

        while let Some(ToVisit {
            id,
            steps_remaining,
        }) = to_visit.pop()
        {
            if visited.contains_key(&id) {
                continue;
            }

            visited.insert(id, steps_remaining);
            if steps_remaining == 0 {
                continue;
            }

            for adjacent_id in self.0.get(&id).unwrap() {
                to_visit.push(ToVisit {
                    id: *adjacent_id,
                    steps_remaining: steps_remaining - 1,
                });
            }
        }

        visited
            .into_iter()
            .filter(|(_, steps)| *steps == 0)
            .map(|(id, _)| id)
            .collect()
    }

    fn steps(&self, start_id: ID, target_id: ID) -> usize {
        let mut visited: HashMap<ID, usize> = HashMap::default();

        #[derive(Eq, PartialEq)]
        struct ToVisit {
            id: ID,
            steps: usize,
        }

        impl Ord for ToVisit {
            fn cmp(&self, other: &Self) -> Ordering {
                // reverse order so that binary heap ends up finding closest things first
                other.steps.cmp(&self.steps)
            }
        }
        impl PartialOrd for ToVisit {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut to_visit = BinaryHeap::default();
        to_visit.push(ToVisit {
            id: start_id,
            steps: 0,
        });

        while let Some(ToVisit { id, steps }) = to_visit.pop() {
            if id == target_id {
                return steps;
            }

            if visited.contains_key(&id) {
                continue;
            }

            visited.insert(id, steps);
            for adjacent_id in self.0.get(&id).unwrap() {
                to_visit.push(ToVisit {
                    id: *adjacent_id,
                    steps: steps + 1,
                });
            }
        }

        unreachable!("unable to find target id from start id");
    }
}

fn find_center(map: &ConnectionMap) -> ID {
    // the center should be exactly N-1 steps from each corner (for a map of N^2 IDs)
    let steps = map.0.len().isqrt() - 1;
    let corners = map.corners();

    let ids = corners
        .into_iter()
        .map(|corner| map.reachable_in_exactly_n_steps(corner, steps))
        .reduce(|acc, reachable| acc.intersection(&reachable).copied().collect())
        .expect("no corners found");
    assert_eq!(ids.len(), 1);

    ids.into_iter().next().unwrap()
}

fn locations_at_distance(location: Location, steps: usize) -> HashSet<Location> {
    let mut locations = HashSet::default();
    for x_step in 0..=steps {
        let x_step = x_step as isize;
        let y_step = steps as isize - x_step;
        locations.insert(location + Step::new(x_step, y_step));
        locations.insert(location + Step::new(x_step, -y_step));
        locations.insert(location + Step::new(-x_step, y_step));
        locations.insert(location + Step::new(-x_step, -y_step));
    }

    locations
}

fn determine_location(
    map: &ConnectionMap,
    known_locations: &HashMap<ID, Location>,
    target_id: ID,
) -> Option<Location> {
    let mut possible_locations: HashMap<ID, HashSet<Location>> = HashMap::default();
    for (start_id, start_location) in known_locations.iter() {
        // start by figuring out how many steps we need to take from each known location to the target id
        let steps = map.steps(*start_id, target_id);

        // then figure out all locations that are that many steps from this location
        possible_locations.insert(*start_id, locations_at_distance(*start_location, steps));
    }

    // then figure out where those intersect
    let common_locations = possible_locations
        .into_values()
        .reduce(|acc, elem| acc.intersection(&elem).copied().collect())
        .unwrap();

    // if there's only one, we can be sure it's right - otherwise return None
    if common_locations.len() == 1 {
        common_locations.into_iter().next()
    } else {
        None
    }
}

fn triangulate(
    map: &ConnectionMap,
    mut known_locations: HashMap<ID, Location>,
    target_id: ID,
) -> Location {
    // we want to end up figuring out target_id, but we need to figure out other fixed locations to
    // be able to tri- / quad- / *-angulate

    // I'm not sure this strategy is guaranteed to work -- but my map had enough singly-known elements
    // to be able to pin down the target

    'outer: loop {
        // start by trying to find our target...
        if let Some(location) = determine_location(map, &known_locations, target_id) {
            return location;
        }

        // we failed, now try to pin down another location that might help
        for id in map.0.keys() {
            if known_locations.contains_key(id) {
                continue;
            }

            if let Some(location) = determine_location(map, &known_locations, *id) {
                known_locations.insert(*id, location);
                continue 'outer;
            }
        }

        panic!("unable to add another known location so this strat is bad :sob:")
    }
}

fn main() {
    let map = ConnectionMap::try_from(&read_input_as_string(2026, 6).unwrap()).unwrap();
    println!("part 1: {}", find_center(&map));

    let known_locations = HashMap::from([
        (1, Location::new(47, 30)),
        (2, Location::new(29, 59)),
        (3, Location::new(56, 35)),
    ]);

    println!("part 2: {:?}", triangulate(&map, known_locations, 2026));
}

#[cfg(test)]
mod tests {
    use super::{find_center, triangulate, ConnectionMap};
    use common::Location;
    use std::collections::HashMap;

    const SAMPLE: &str = "\
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";

    #[test]
    fn test_part1() {
        let map = ConnectionMap::try_from(SAMPLE).unwrap();
        assert_eq!(find_center(&map), 6);
    }

    #[test]
    fn test_part2() {
        let map = ConnectionMap::try_from(SAMPLE).unwrap();
        let known_locations = HashMap::from([
            (1, Location::new(11, 20)),
            (2, Location::new(10, 22)),
            (3, Location::new(12, 20)),
        ]);

        assert_eq!(triangulate(&map, known_locations, 7), Location::new(12, 22));
    }
}
