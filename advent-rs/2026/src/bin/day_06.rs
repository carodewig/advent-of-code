//! Obscured Airfield

use common::read_input_as_string;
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

fn main() {
    let map = ConnectionMap::try_from(&read_input_as_string(2026, 6).unwrap()).unwrap();
    println!("part 1: {}", find_center(&map));
}

#[cfg(test)]
mod tests {
    use super::{find_center, ConnectionMap};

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
    fn test_part2() {}
}
