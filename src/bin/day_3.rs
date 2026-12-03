use std::collections::{HashMap, HashSet};

#[derive(Eq, Hash, PartialEq, Clone, Copy, Debug)]
struct Coordinate {
    x: i32,
    y: i32,
}

fn parse_input(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().map(|c| c == '#').collect())
        .collect()
}

fn get_potential_top_side_lines(
    tree_map: &[Vec<bool>],
    allow_rotations: bool,
) -> HashSet<(Coordinate, Coordinate)> {
    let mut line_combinations = HashMap::<Coordinate, Vec<Coordinate>>::new();

    for (y, map_slice) in tree_map.iter().enumerate() {
        for (x, &is_tree) in map_slice.iter().enumerate() {
            if is_tree {
                let x = x as i32;
                let y = y as i32;

                line_combinations.insert(Coordinate { x, y }, Vec::new());

                for (line_start_coordinate, line_end_coordinates) in line_combinations.iter_mut() {
                    if allow_rotations {
                        if (line_start_coordinate.x < x && line_start_coordinate.y == y)
                            || (line_start_coordinate.x < x && line_start_coordinate.y < y)
                        {
                            line_end_coordinates.push(Coordinate { x, y });
                        }
                    } else if line_start_coordinate.x < x && line_start_coordinate.y == y {
                        line_end_coordinates.push(Coordinate { x, y });
                    }
                }
            }
        }
    }

    let mut lines = HashSet::new();

    for (line_start_coordinate, line_end_coordinates) in line_combinations.iter() {
        for line_end_coordinate in line_end_coordinates {
            lines.insert((*line_start_coordinate, *line_end_coordinate));
        }
    }

    lines
}

fn calculate_bottom_side(top_side: &(Coordinate, Coordinate)) -> (Coordinate, Coordinate) {
    let (top_side_start, top_side_end) = *top_side;

    let bottom_side_start = Coordinate {
        x: top_side_start.x - (top_side_end.y - top_side_start.y),
        y: top_side_start.y + (top_side_end.x - top_side_start.x),
    };
    let bottom_side_end = Coordinate {
        x: bottom_side_start.x + (top_side_end.x - top_side_start.x),
        y: bottom_side_start.y + (top_side_end.y - top_side_start.y),
    };

    (bottom_side_start, bottom_side_end)
}

fn has_tree(tree_map: &[Vec<bool>], coordinate: &Coordinate) -> bool {
    coordinate.x >= 0
        && coordinate.y >= 0
        && (coordinate.y as usize) < tree_map.len()
        && (coordinate.x as usize) < tree_map[coordinate.y as usize].len()
        && tree_map[coordinate.y as usize][coordinate.x as usize]
}

fn count_squares(tree_map: &[Vec<bool>], allow_rotations: bool) -> usize {
    let potential_top_side_lines = get_potential_top_side_lines(tree_map, allow_rotations);

    let mut count = 0;
    for potential_top_side_line in potential_top_side_lines {
        let potential_bottom_side_line = calculate_bottom_side(&potential_top_side_line);
        if has_tree(tree_map, &potential_bottom_side_line.0)
            && has_tree(tree_map, &potential_bottom_side_line.1)
        {
            count += 1;
        }
    }

    count
}

fn main() {
    let input = include_str!("../inputs/data_day_3.txt");
    let tree_map = parse_input(input);

    // Solution for puzzle 1
    println!(
        "The map has {} squares without rotations",
        count_squares(&tree_map, false)
    );

    // Solution for puzzle 2
    println!(
        "The map has {} squares with rotations",
        count_squares(&tree_map, true)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        assert_eq!(parse_input("..."), vec![vec![false, false, false]]);
        assert_eq!(parse_input("#.#"), vec![vec![true, false, true]]);
        assert_eq!(
            parse_input("...\n###"),
            vec![vec![false, false, false], vec![true, true, true]]
        );
    }

    #[test]
    fn test_get_potential_top_side_lines() {
        let tree_map = [
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
        ];
        assert_eq!(
            get_potential_top_side_lines(&tree_map, false),
            HashSet::new()
        );
        assert_eq!(
            get_potential_top_side_lines(&tree_map, true),
            HashSet::new()
        );

        let tree_map = [
            vec![true, false, false, false, true],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![true, false, false, false, true],
        ];
        assert_eq!(
            get_potential_top_side_lines(&tree_map, false),
            HashSet::from_iter(vec![
                (Coordinate { x: 0, y: 0 }, Coordinate { x: 4, y: 0 }),
                (Coordinate { x: 0, y: 4 }, Coordinate { x: 4, y: 4 })
            ])
        );
        assert_eq!(
            get_potential_top_side_lines(&tree_map, true),
            HashSet::from_iter(vec![
                (Coordinate { x: 0, y: 0 }, Coordinate { x: 4, y: 0 }),
                (Coordinate { x: 0, y: 4 }, Coordinate { x: 4, y: 4 }),
                (Coordinate { x: 0, y: 0 }, Coordinate { x: 4, y: 4 })
            ])
        );
    }

    #[test]
    fn test_calculate_bottom_side() {
        let top_side = (Coordinate { x: 0, y: 0 }, Coordinate { x: 1, y: 0 });
        assert_eq!(
            calculate_bottom_side(&top_side),
            (Coordinate { x: 0, y: 1 }, Coordinate { x: 1, y: 1 })
        );

        let top_side = (Coordinate { x: 1, y: 0 }, Coordinate { x: 4, y: 1 });
        assert_eq!(
            calculate_bottom_side(&top_side),
            (Coordinate { x: 0, y: 3 }, Coordinate { x: 3, y: 4 })
        );

        let top_side = (Coordinate { x: 2, y: 0 }, Coordinate { x: 4, y: 2 });
        assert_eq!(
            calculate_bottom_side(&top_side),
            (Coordinate { x: 0, y: 2 }, Coordinate { x: 2, y: 4 })
        );
    }

    #[test]
    fn test_has_tree() {
        let tree_map = [vec![true, false], vec![false, false], vec![false, false]];

        assert!(!has_tree(&tree_map, &Coordinate { x: -1, y: 0 }));
        assert!(!has_tree(&tree_map, &Coordinate { x: 0, y: -1 }));
        assert!(!has_tree(&tree_map, &Coordinate { x: 2, y: 0 }));
        assert!(!has_tree(&tree_map, &Coordinate { x: 0, y: 3 }));
        assert!(has_tree(&tree_map, &Coordinate { x: 0, y: 0 }));
    }

    #[test]
    fn test_count_squares() {
        let tree_map = [
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
        ];
        assert_eq!(count_squares(&tree_map, false), 0);
        assert_eq!(count_squares(&tree_map, true), 0);

        let tree_map = [
            vec![true, false, false, false, true],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![true, false, false, false, true],
        ];
        assert_eq!(count_squares(&tree_map, false), 1);
        assert_eq!(count_squares(&tree_map, true), 1);

        let tree_map = [
            vec![false, true, false, false, false],
            vec![false, false, false, false, true],
            vec![false, false, false, false, false],
            vec![true, false, false, false, false],
            vec![false, false, false, true, false],
        ];
        assert_eq!(count_squares(&tree_map, false), 0);
        assert_eq!(count_squares(&tree_map, true), 1);

        let tree_map = [
            vec![true, false, false, false, true],
            vec![false, false, false, false, false],
            vec![false, false, true, false, true],
            vec![false, false, false, false, false],
            vec![true, false, true, false, true],
        ];
        assert_eq!(count_squares(&tree_map, false), 2);
        assert_eq!(count_squares(&tree_map, true), 2);

        let tree_map = [
            vec![false, true, true, false, false],
            vec![false, true, true, false, true],
            vec![false, false, false, false, false],
            vec![true, false, true, true, false],
            vec![false, false, true, true, false],
        ];
        assert_eq!(count_squares(&tree_map, false), 2);

        let tree_map = [
            vec![true, false, true, true, true],
            vec![false, true, true, false, true],
            vec![true, true, false, true, true],
            vec![false, true, false, true, false],
            vec![false, true, true, false, true],
        ];
        assert_eq!(count_squares(&tree_map, true), 5);
    }
}
