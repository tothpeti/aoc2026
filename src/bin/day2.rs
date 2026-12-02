use aoc2026::read_input;

fn solve_part1(waypoints: &str, program: &str) -> usize {
    let mut total_distance: usize = 0;
    let program: Vec<char> = program.chars().collect();
    let waypoint_chars: Vec<char> = waypoints.chars().collect();
    let mut waypoint_idx: usize = 0;
    let mut steps = 0;
    let mut last_idx = 0;

    for instruction in program {
        loop {
            // Need this step to meet the requirements (especially the case when 'roybgv' program is used
            if last_idx == waypoint_idx {
                waypoint_idx += 1;
                steps += 1;
                continue;
            }

            let new_idx = waypoint_idx % 6;
            let current_waypoint = waypoint_chars.get(new_idx).unwrap();

            if instruction == *current_waypoint {
                last_idx = waypoint_idx;
                break
            }

            waypoint_idx += 1;
            steps += 1;
        }

        total_distance += steps;

        // Stepping to the next character (avoid reading the same character again
        // at the beginning of the next round
        waypoint_idx += 1;
        steps = 1;
    }

    total_distance
}


fn main() {
    let program: String = read_input(2);
    let waypoints: &str = "roygbv";
    let part1_solution = solve_part1(waypoints, &program);

    println!("{:?}", part1_solution);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "roygbv";
    const TEST_INPUT2: &str = "rvbgyo";

    #[test]
    fn solve_part1_v1() {
        let program: &str = "obbvb";
        let result = solve_part1(TEST_INPUT, program);

        assert_eq!(result, 16)
    }

    #[test]
    fn solve_part1_v2() {
        let program: &str = "roygbv";
        let result = solve_part1(TEST_INPUT, program);

        assert_eq!(result, 11)
    }

    #[test]
    fn solve_part1_v3() {
        let program: &str = "vbgyor";
        let result = solve_part1(TEST_INPUT, program);

        assert_eq!(result, 30)
    }

    #[test]
    fn solve_part1_v4() {
        let program: &str = "vvvvvv";
        let result = solve_part1(TEST_INPUT, program);

        assert_eq!(result, 35)
    }

}