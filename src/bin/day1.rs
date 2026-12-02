use std::collections::HashMap;
use itertools::Itertools;
use aoc2026::read_input;

pub fn solve_part1(data: &Vec<i64>) -> i64 {
    let occurrence_map = build_occurrence_map(data);

    occurrence_map.iter()
        .k_largest_by(3, |(k1, v1), (k2, v2)| {
            v1.cmp(v2).then_with(|| k2.cmp(k1))
        })
        .fold(1, |acc, (id, _)| acc * id)
}

pub fn solve_part2(data: &Vec<i64>) -> i64 {
    let occurrence_map = build_occurrence_map(&data);

    occurrence_map.iter()
        .k_smallest_by(3, |(k1, v1), (k2, v2)| {
            v1.cmp(v2).then_with(|| k2.cmp(k1))
        })
        .fold(1, |acc, (id, _)| acc * id)
}

fn build_occurrence_map(data: &[i64]) -> HashMap<i64, i64> {
    let mut occurrence_map = HashMap::new();

    for x in data {
        let _ = *occurrence_map.entry(*x)
            .and_modify(|d| { *d += 1 })
            .or_insert(0);
    }

    occurrence_map
}

pub fn clean_input(input: &str) -> Vec<i64> {
    input.lines()
        .map(|line| line.trim().parse::<i64>().unwrap())
        .collect()
}

fn main() {
    let input = read_input(1);
    let cleaned_input = clean_input(&input);

    let part1_solution = solve_part1(&cleaned_input);
    println!("{:?}", part1_solution);

    let part2_solution = solve_part2(&cleaned_input);
    println!("{:?}", part2_solution);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_most_common_ids() {
        let input: &str = "57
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

        let cleaned_input = clean_input(input);
        let res = solve_part1(&cleaned_input);
        assert_eq!(res, 186276);
    }

    #[test]
    fn three_least_common_ids() {
        let input: &str = "57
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

        let cleaned_input = clean_input(input);
        let res = solve_part2(&cleaned_input);
        assert_eq!(res, 193050);
    }
}