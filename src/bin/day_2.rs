use std::collections::HashMap;
use std::iter::once;

fn parse_input(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

fn measure_waypoint_distance(current_waypoint: char, next_waypoint: char) -> usize {
    let waypoint_pattern = "roygbv";

    if let Some(current_waypoint_index) = waypoint_pattern.find(current_waypoint)
        && let Some(next_waypoint_index) = waypoint_pattern.find(next_waypoint)
    {
        if current_waypoint_index < next_waypoint_index {
            next_waypoint_index - current_waypoint_index
        } else {
            waypoint_pattern.len() - current_waypoint_index + next_waypoint_index
        }
    } else {
        0
    }
}

fn measure_program_distance(program: &[char]) -> usize {
    once(['r', program[0]].as_slice())
        .chain(program.windows(2))
        .map(|waypoints| measure_waypoint_distance(waypoints[0], waypoints[1]))
        .sum::<usize>()
}

fn count_waypoints(program: &[char]) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for waypoint in program {
        *counts.entry(*waypoint).or_insert(0) += 1;
    }
    counts
}

fn greedily_optimize_program(program: &[char]) -> Vec<char> {
    let mut remaining_program_waypoints = count_waypoints(program);
    let mut optimized_program = Vec::new();
    let mut current_waypoint = 'r';

    while !remaining_program_waypoints.is_empty() {
        current_waypoint = remaining_program_waypoints
            .iter()
            .max_by_key(|(waypoint, _)| measure_waypoint_distance(current_waypoint, **waypoint))
            .map(|(waypoint, _)| *waypoint)
            .unwrap();

        if remaining_program_waypoints[&current_waypoint] == 1 {
            remaining_program_waypoints.remove(&current_waypoint);
        } else {
            remaining_program_waypoints.insert(
                current_waypoint,
                remaining_program_waypoints[&current_waypoint] - 1,
            );
        }

        optimized_program.push(current_waypoint);
    }

    optimized_program
}

fn main() {
    let input = include_str!("../inputs/data_day_2.txt");
    let program = parse_input(input);

    // Solution for puzzle 1
    let distance = measure_program_distance(&program);
    println!("The robot travelled a total distance of {}", distance);

    // Solution for puzzle 2
    let optimized_program = greedily_optimize_program(&program);
    let optimized_distance = measure_program_distance(&optimized_program);
    println!(
        "The optimized program travelled a total distance of {}",
        optimized_distance
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "abc";
        let result = parse_input(input);
        assert_eq!(result, vec!['a', 'b', 'c']);
    }

    #[test]
    fn test_measure_waypoint_distance() {
        assert_eq!(measure_waypoint_distance('r', 'o'), 1);
        assert_eq!(measure_waypoint_distance('o', 'b'), 3);
        assert_eq!(measure_waypoint_distance('b', 'b'), 6);
        assert_eq!(measure_waypoint_distance('b', 'v'), 1);
        assert_eq!(measure_waypoint_distance('v', 'b'), 5);
    }

    #[test]
    fn test_measure_program_distance() {
        assert_eq!(measure_program_distance(&['o', 'b', 'b', 'v', 'b']), 16);
        assert_eq!(
            measure_program_distance(&['r', 'o', 'y', 'g', 'b', 'v']),
            11
        );
        assert_eq!(
            measure_program_distance(&['v', 'b', 'g', 'y', 'o', 'r']),
            30
        );
        assert_eq!(
            measure_program_distance(&['v', 'v', 'v', 'v', 'v', 'v']),
            35
        );
    }

    #[test]
    fn test_greedily_optimize_program() {
        assert_eq!(
            greedily_optimize_program(&['r', 'y', 'b', 'r', 'y', 'b']),
            vec!['r', 'r', 'b', 'b', 'y', 'y']
        );
        assert_eq!(
            greedily_optimize_program(&['v', 'r', 'v', 'b', 'v', 'g']),
            vec!['r', 'v', 'v', 'v', 'b', 'g']
        );
    }
}
