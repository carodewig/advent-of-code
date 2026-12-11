//! Dusty Shed

use common::read_input_as_string;
use itertools::Itertools;

type ContainerID = usize;

fn parse_ids(lines: &str) -> Vec<ContainerID> {
    lines
        .split('\n')
        .filter_map(|line| line.trim().parse().ok())
        .collect()
}

/// Count container IDs and return a Vec of unique `ContainerIDs`, sorted by frequency (increasing).
fn container_ids_by_frequency(ids: &[ContainerID]) -> Vec<ContainerID> {
    let id_frequency_map = ids.iter().counts_by(|c| *c);
    id_frequency_map
        .into_iter()
        .sorted_unstable_by_key(|(_id, count)| *count)
        .map(|(id, _count)| id)
        .collect()
}

fn compute_id_score(iterator: impl Iterator<Item = ContainerID>) -> usize {
    iterator.take(3).reduce(|acc, id| acc * id).unwrap_or(0)
}

fn part1(ids: &[ContainerID]) -> usize {
    compute_id_score(container_ids_by_frequency(ids).into_iter().rev())
}

fn part2(ids: &[ContainerID]) -> usize {
    compute_id_score(container_ids_by_frequency(ids).into_iter())
}

fn main() {
    let container_ids = parse_ids(&read_input_as_string(2026, 1).unwrap());
    println!("{}", part1(&container_ids));
    println!("{}", part2(&container_ids));
}

#[cfg(test)]
mod tests {
    use super::{parse_ids, part1, part2};

    const SAMPLE: &str = "\
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse_ids(&SAMPLE)), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse_ids(&SAMPLE)), 193050);
    }
}
