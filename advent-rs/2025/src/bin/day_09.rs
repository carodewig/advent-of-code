//! Movie Theater

use common::{read_input_as_string, Location};
use itertools::Itertools;

fn parse_location(line: &str) -> Option<Location> {
    let mut elems = line.trim().split(',');
    let x = elems.next()?.parse().ok()?;
    let y = elems.next()?.parse().ok()?;
    Some(Location { x, y })
}

fn parse(input: &str) -> Vec<Location> {
    input.split('\n').filter_map(parse_location).collect()
}

fn area(location1: &Location, location2: &Location) -> isize {
    let x = 1 + (location1.x - location2.x).abs();
    let y = 1 + (location1.y - location2.y).abs();
    x * y
}

fn largest_area(locations: &[Location]) -> isize {
    locations
        .iter()
        .combinations(2)
        .map(|pair| (pair[0], pair[1]))
        .map(|(location1, location2)| area(location1, location2))
        .max()
        .unwrap_or(0)
}

fn part1(locations: &[Location]) -> isize {
    largest_area(locations)
}

fn main() {
    let locations = parse(&read_input_as_string(2025, 9).unwrap());
    assert_eq!(part1(&locations), 4777409595);
    // assert_eq!(part2(&junction_boxes), 9_617_397_716);
}

#[cfg(test)]
mod tests {
    use super::{parse, part1};

    const SAMPLE: &str = "\
        7,1
        11,1
        11,7
        9,7
        9,5
        2,5
        2,3
        7,3";

    #[test]
    fn test_part1() {
        let locations = parse(SAMPLE);
        assert_eq!(part1(&locations), 50);
    }
}
