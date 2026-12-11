//! Fulminating Farmland

use common::read_input_as_string;

type Waypoint = char;
type Program = Vec<Waypoint>;

const MAP_GENERATOR: [Waypoint; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn map() -> impl Iterator<Item = Waypoint> {
    std::iter::repeat(MAP_GENERATOR).flatten()
}

fn parse_program(program: &str) -> Program {
    program.chars().collect()
}

fn part1(program: &Program) -> usize {
    let mut distance = 0;
    let mut waypoint_map = map();

    #[allow(unused_assignments)]
    let mut current_waypoint = waypoint_map.next().unwrap();

    for target_waypoint in program {
        current_waypoint = waypoint_map.next().unwrap();
        distance += 1;

        while &current_waypoint != target_waypoint {
            current_waypoint = waypoint_map.next().unwrap();
            distance += 1;
        }
    }

    distance
}

fn part2(mut program: Program) -> usize {
    let mut distance = 0;
    let mut waypoint_map = map();

    #[allow(unused_assignments)]
    let mut current_waypoint = waypoint_map.next().unwrap();

    while !program.is_empty() {
        // pop off the instruction that will take us the farthest
        let waypoints_by_distance: Vec<Waypoint> = map()
            .skip_while(|waypoint| waypoint != &current_waypoint)
            .skip(1)
            .take(MAP_GENERATOR.len())
            .collect();
        let mut target_waypoint = None;
        for candidate_waypoint in waypoints_by_distance.into_iter().rev() {
            if let Some(index) = program.iter().position(|w| w == &candidate_waypoint) {
                program.swap_remove(index);
                target_waypoint = Some(candidate_waypoint);
                break;
            }
        }

        let target_waypoint = target_waypoint.unwrap();

        // then walk through the map
        current_waypoint = waypoint_map.next().unwrap();
        distance += 1;

        while current_waypoint != target_waypoint {
            current_waypoint = waypoint_map.next().unwrap();
            distance += 1;
        }
    }

    distance
}

fn main() {
    let program = parse_program(&read_input_as_string(2026, 2).unwrap());
    println!("{}", part1(&program));
    println!("{}", part2(program));
}

#[cfg(test)]
mod tests {
    use super::{parse_program, part1, part2};

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse_program("obbvb")), 16);
        assert_eq!(part1(&parse_program("roygbv")), 11);
        assert_eq!(part1(&parse_program("vbgyor")), 30);
        assert_eq!(part1(&parse_program("vvvvvv")), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(parse_program("rybryb")), 32);
        assert_eq!(part2(parse_program("vrvbvg")), 33);
        assert_eq!(part2(parse_program("groovyyoyo")), 55);
        assert_eq!(part2(parse_program("roygbvroygbvroygbv")), 103);
    }
}
