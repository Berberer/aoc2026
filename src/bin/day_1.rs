use std::collections::HashMap;

fn parse_input(input: &str) -> Vec<i32> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn count_ids(ids: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();
    for id in ids {
        *counts.entry(*id).or_insert(0) += 1;
    }
    counts
}

fn sort_ids_by_count(id_counts: HashMap<i32, usize>) -> Vec<i32> {
    let mut id_counts = Vec::from_iter(id_counts.iter());
    id_counts.sort_by_key(|&(_, count)| count);
    id_counts.iter().map(|(id, _)| **id).collect()
}

fn main() {
    let input = include_str!("../inputs/data_day_1.txt");
    let ids = parse_input(input);
    let id_counts = count_ids(&ids);
    let sorted_ids = sort_ids_by_count(id_counts);

    // Solution for puzzle 1
    let most_common_ids_product = sorted_ids.iter().rev().take(3).product::<i32>();
    println!(
        "Product of top 3 most common IDs is: {}",
        most_common_ids_product
    );

    // Solution for puzzle 2
    let least_common_ids_product = sorted_ids.iter().take(3).product::<i32>();
    println!(
        "Product of top 3 least common IDs is: {}",
        least_common_ids_product
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "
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
            76
        ";
        assert_eq!(
            parse_input(input),
            vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ]
        );
    }

    #[test]
    fn test_count_ids() {
        let ids = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let id_counts = count_ids(&ids);
        assert_eq!(id_counts.get(&57), Some(&6));
        assert_eq!(id_counts.get(&55), Some(&1));
        assert_eq!(id_counts.get(&76), Some(&4));
        assert_eq!(id_counts.get(&78), Some(&3));
        assert_eq!(id_counts.get(&45), Some(&2));
        assert_eq!(id_counts.get(&43), Some(&5));
    }

    #[test]
    fn test_sort_ids_by_count() {
        let id_counts = HashMap::from([(57, 6), (55, 1), (76, 4), (78, 3), (45, 2), (43, 5)]);
        let sorted_ids = sort_ids_by_count(id_counts);
        assert_eq!(sorted_ids, vec![55, 45, 78, 76, 43, 57]);
    }
}
