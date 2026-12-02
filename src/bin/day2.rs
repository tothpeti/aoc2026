use std::collections::HashMap;
use aoc2026::read_input;

const WAYPOINTS: &str = "roygbv";

fn solve_part1(program: &str) -> usize {
    let mut waypoints = WAYPOINTS.chars().cycle();

    // Move to the starting position
    let _starting_waypoint = waypoints.next().unwrap();
    let mut moves = 0;

    for instruction in program.chars() {
        let index = waypoints
            .position(|wp| wp == instruction)
            .unwrap();

        moves += index + 1;
    }

    moves
}

fn solve_part2(program: &str) -> usize {
    let mut instruction_map: HashMap<char, usize> = HashMap::new();
    for c in program.chars() {
        instruction_map
            .entry(c)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    let mut waypoints_rev = WAYPOINTS.chars().rev().cycle();
    let mut waypoints = WAYPOINTS.chars().cycle();

    let mut max_input: Vec<char> = vec![];
    let mut current_waypoint = waypoints.next().unwrap();

    while !instruction_map.is_empty() {
        let mut it = (&mut waypoints_rev)
            .skip_while(|c| c != &current_waypoint);

        // we process the matched waypoint until there is no occurrence left
        // if there is still occurrence then breaking from this loop to then reentering into it to subtract from the same entry
        // if no occurrence left ... moving reverse waypoint to one to the "left"
        let next_waypoint = loop {
            let next = it.next().unwrap();
            let entry = instruction_map.get_mut(&next);

            if let Some(value) = entry && *value > 0 {
                *value -= 1;

                let return_value = *value;
                if return_value == 0 {
                    instruction_map.remove(&next);
                }

                break next;
            }
        };

        max_input.push(next_waypoint);
        current_waypoint = next_waypoint;
    }

    // Once we fully processed the instruction map
    let mut waypoints = WAYPOINTS.chars().cycle();

    // Move to the starting position
    let _starting_waypoint = waypoints.next().unwrap();
    let mut moves = 0;

    for instruction in max_input {
        let index = waypoints
            .position(|wp| wp == instruction)
            .unwrap();

        moves += index + 1;
    }

    moves
}


fn main() {
    let program: String = read_input(2);
    let part1_solution = solve_part1(&program);
    let part2_solution = solve_part2(&program);

    println!("{:?}", part1_solution);
    println!("{:?}", part2_solution);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_part1_v1() {
        let program: &str = "obbvb";
        let result = solve_part1(program);

        assert_eq!(result, 16)
    }

    #[test]
    fn solve_part1_v2() {
        let program: &str = "roygbv";
        let result = solve_part1(program);

        assert_eq!(result, 11)
    }

    #[test]
    fn solve_part1_v3() {
        let program: &str = "vbgyor";
        let result = solve_part1(program);

        assert_eq!(result, 30)
    }

    #[test]
    fn solve_part1_v4() {
        let program: &str = "vvvvvv";
        let result = solve_part1(program);

        assert_eq!(result, 35)
    }

    #[test]
    fn solve_part2_v1() {
        let program: &str = "rybryb";
        let result = solve_part2(program);

        assert_eq!(result, 32)
    }

    #[test]
    fn solve_part2_v2() {
        let program: &str = "vrvbvg";
        let result = solve_part2(program);

        assert_eq!(result, 33)
    }

    #[test]
    fn solve_part2_v3() {
        let program: &str = "groovyyoyo";
        let result = solve_part2(program);

        assert_eq!(result, 55)
    }
    #[test]
    fn solve_part2_v4() {
        let program: &str = "roygbvroygbvroygbv";
        let result = solve_part2(program);

        assert_eq!(result, 103)
    }
}