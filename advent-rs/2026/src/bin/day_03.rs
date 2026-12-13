//! Foggy Forest

use common::{read_input_as_string, Location};
use std::collections::HashSet;

#[derive(Debug, Default)]
struct TreeMap {
    trees: HashSet<Location>,
    max_x: isize,
    max_y: isize,
}

impl<S: AsRef<str>> From<S> for TreeMap {
    fn from(input: S) -> Self {
        let mut tree_map = Self::default();
        for (y, line) in input.as_ref().lines().enumerate() {
            tree_map.max_y = tree_map.max_y.max(y.cast_signed());

            for (x, elem) in line.trim().chars().enumerate() {
                tree_map.max_x = tree_map.max_x.max(x.cast_signed());
                if elem == '#' {
                    tree_map
                        .trees
                        .insert(Location::new(x.cast_signed(), y.cast_signed()));
                }
            }
        }

        tree_map
    }
}

impl TreeMap {
    fn out_of_bounds(&self, location: &Location) -> bool {
        location.x > self.max_x || location.y > self.max_y || location.x < 0 || location.y < 0
    }

    fn any_out_of_bounds(&self, locations: &[Location]) -> bool {
        locations
            .iter()
            .any(|location| self.out_of_bounds(location))
    }

    fn all_trees(&self, locations: &[Location]) -> bool {
        locations
            .iter()
            .all(|location| self.trees.contains(location))
    }
}

fn part1(tree_map: &TreeMap) -> usize {
    let mut num_squares = 0;
    for tree_location in tree_map.trees.iter().copied() {
        // count all squares which have this tree as the top left corner
        for step_size in 1.. {
            let other_tree_candidates = Vec::from([
                tree_location + Location::new(0, step_size),
                tree_location + Location::new(step_size, 0),
                tree_location + Location::new(step_size, step_size),
            ]);

            if tree_map.any_out_of_bounds(&other_tree_candidates) {
                break;
            }
            if tree_map.all_trees(&other_tree_candidates) {
                num_squares += 1;
            }
        }
    }

    num_squares
}

fn part2(tree_map: &TreeMap) -> usize {
    let mut num_squares = 0;
    for tree_location in tree_map.trees.iter().copied() {
        for step_size in 1.. {
            let mut all_out_of_bounds = true;

            for y_step in 0..step_size {
                let x_step = step_size - y_step;
                let other_tree_candidates = Vec::from([
                    tree_location + Location::new(x_step, y_step),
                    tree_location + Location::new(-y_step, x_step),
                    tree_location + Location::new(x_step - y_step, x_step + y_step),
                ]);

                if tree_map.any_out_of_bounds(&other_tree_candidates) {
                    continue;
                }

                all_out_of_bounds = false;
                if tree_map.all_trees(&other_tree_candidates) {
                    num_squares += 1;
                }
            }

            if all_out_of_bounds {
                break;
            }
        }
    }

    num_squares
}

fn main() {
    let tree_map = TreeMap::from(read_input_as_string(2026, 3).unwrap());
    println!("{}", part1(&tree_map));
    println!("{}", part2(&tree_map));
}

#[cfg(test)]
mod tests {
    use super::{part1, part2, TreeMap};

    const SAMPLE1: &str = "\
        #...#
        .....
        .....
        .....
        #...#";
    const SAMPLE2: &str = "\
        .#..#
        .....
        .....
        .#..#
        .....";
    const SAMPLE3: &str = "\
        .....
        .....
        .##..
        .##..
        .....";
    const SAMPLE4: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";
    const SAMPLE5: &str = "\
        #..#
        .##.
        .##.
        #..#";
    const SAMPLE6: &str = "\
        #...#
        .....
        ..#.#
        .....
        #.#.#";
    const SAMPLE7: &str = "\
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#";
    const SAMPLE8: &str = "\
        .##..
        .##.#
        .....
        #.##.
        ..##.";
    const SAMPLE9: &str = "\
        #.#.#
        .....
        #.#.#
        .....
        #.#.#";
    const SAMPLE10: &str = "\
        #####
        #####
        #####
        #####
        #####";
    const SAMPLE11: &str = "\
        .#...
        ....#
        .....
        #....
        ...#.";
    const SAMPLE12: &str = "\
        ..#..
        .....
        #...#
        .....
        ..#..";
    const SAMPLE13: &str = "\
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";
    const SAMPLE14: &str = "\
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";
    const SAMPLE15: &str = "\
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";
    const SAMPLE16: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";
    const SAMPLE17: &str = "\
        #######
        #######
        #######
        #######
        #######
        #######
        #######";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&TreeMap::from(SAMPLE1)), 1);
        assert_eq!(part1(&TreeMap::from(SAMPLE2)), 1);
        assert_eq!(part1(&TreeMap::from(SAMPLE3)), 1);
        assert_eq!(part1(&TreeMap::from(SAMPLE4)), 1);
        assert_eq!(part1(&TreeMap::from(SAMPLE5)), 2);
        assert_eq!(part1(&TreeMap::from(SAMPLE6)), 2);
        assert_eq!(part1(&TreeMap::from(SAMPLE7)), 2);
        assert_eq!(part1(&TreeMap::from(SAMPLE8)), 2);
        assert_eq!(part1(&TreeMap::from(SAMPLE9)), 5);
        assert_eq!(part1(&TreeMap::from(SAMPLE10)), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&TreeMap::from(SAMPLE1)), 1);
        assert_eq!(part2(&TreeMap::from(SAMPLE11)), 1);
        assert_eq!(part2(&TreeMap::from(SAMPLE12)), 1);
        assert_eq!(part2(&TreeMap::from(SAMPLE13)), 1);
        assert_eq!(part2(&TreeMap::from(SAMPLE14)), 6);
        assert_eq!(part2(&TreeMap::from(SAMPLE15)), 6);
        assert_eq!(part2(&TreeMap::from(SAMPLE16)), 5);
        assert_eq!(part2(&TreeMap::from(SAMPLE17)), 196);
    }
}
