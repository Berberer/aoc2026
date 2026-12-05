fn parse_input(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

fn construct_instructions_options_with_length(
    length: usize,
    barcode: &[char],
) -> Option<Vec<Option<char>>> {
    let chunks = barcode.chunks(length).collect::<Vec<&[char]>>();

    let mut instruction_candidates = Vec::new();

    for i in 0..length {
        let mut chunk_char = None;

        for chunk in &chunks {
            if chunk.len() > i && chunk[i] != '?' {
                if chunk_char.is_none() || chunk[i] == chunk_char.unwrap() {
                    chunk_char = Some(chunk[i]);
                } else {
                    return None;
                }
            }
        }

        instruction_candidates.push(chunk_char);
    }

    Some(instruction_candidates)
}

fn search_shortest_valid_instructions(barcode: &[char]) -> Option<Vec<char>> {
    for n in 1..=barcode.len() {
        let instruction_options = construct_instructions_options_with_length(n, barcode);
        if let Some(instructions) = instruction_options {
            return Some(
                instructions
                    .iter()
                    .map(|instruction_option| {
                        if let Some(instruction) = instruction_option {
                            *instruction
                        } else {
                            'r'
                        }
                    })
                    .collect(),
            );
        }
    }

    None
}

fn main() {
    let input = include_str!("../inputs/data_day_4.txt");
    let barcodes = parse_input(input);

    // Solution for puzzle 1
    let sum_of_instructions = barcodes
        .iter()
        .map(|barcode| search_shortest_valid_instructions(barcode).unwrap().len())
        .sum::<usize>();
    println!("Sum of shortest valid instructions: {sum_of_instructions}");

    // Solution for puzzle 2
    let merged_barcode = barcodes.iter().flatten().cloned().collect::<Vec<char>>();
    let instruction_for_extended_barcode =
        search_shortest_valid_instructions(&merged_barcode).unwrap();
    println!(
        "Length of the shortest valid instructions for the merged barcode: {}",
        instruction_for_extended_barcode.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "
            rgbrgbrgbr
            ?rv
            o??v???y
        ";
        assert_eq!(
            parse_input(input),
            vec![
                vec!['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b', 'r'],
                vec!['?', 'r', 'v'],
                vec!['o', '?', '?', 'v', '?', '?', '?', 'y'],
            ]
        )
    }

    #[test]
    fn test_construct_instructions_with_length() {
        assert_eq!(
            construct_instructions_options_with_length(
                2,
                &['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b']
            ),
            None
        );
        assert_eq!(
            construct_instructions_options_with_length(
                3,
                &['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b']
            ),
            Some(vec![Some('r'), Some('g'), Some('b')])
        );
        assert_eq!(
            construct_instructions_options_with_length(2, &['?', 'r', 'v']),
            Some(vec![Some('v'), Some('r')])
        );
        assert_eq!(
            construct_instructions_options_with_length(3, &['?', 'r', 'v']),
            Some(vec![None, Some('r'), Some('v')])
        );
        assert_eq!(
            construct_instructions_options_with_length(
                3,
                &['o', '?', '?', 'v', '?', '?', '?', 'y']
            ),
            None
        );
        assert_eq!(
            construct_instructions_options_with_length(
                5,
                &['o', '?', '?', 'v', '?', '?', '?', 'y']
            ),
            Some(vec![Some('o'), None, Some('y'), Some('v'), None])
        );
    }

    #[test]
    fn test_search_shortest_valid_instructions() {
        assert_eq!(
            search_shortest_valid_instructions(&['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b'])
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            search_shortest_valid_instructions(&['?', 'r', 'v'])
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            search_shortest_valid_instructions(&['o', '?', '?', 'v', '?', '?', '?', 'y'])
                .unwrap()
                .len(),
            5
        );
        assert_eq!(
            search_shortest_valid_instructions(&['?', '?', 'b', 'g', '?', 'v', '?', '?'])
                .unwrap()
                .len(),
            4
        );
        assert_eq!(
            search_shortest_valid_instructions(&['?', '?', 'b', '?', '?', '?', '?', '?'])
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            search_shortest_valid_instructions(&['?', '?', '?'])
                .unwrap()
                .len(),
            1
        );
    }
}
