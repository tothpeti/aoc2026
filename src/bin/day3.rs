use aoc2026::read_input;

fn solve_part1(input: &Vec<Vec<char>>) -> usize {
    let rows: usize = input.len();
    let cols: usize = input.get(0).unwrap().len();
    let mut total_square_count: usize = 0;

    for i in 0..rows {
        for j in 0..cols {
            if input[i][j] == '#' {
                let count = collect_all_possible_untilted_squares(i, j, &input);
                total_square_count += count;
            }
        }
    }

    total_square_count
}

fn solve_part2(input: &Vec<Vec<char>>) -> usize {
    let rows: usize = input.len();
    let cols: usize = input.get(0).unwrap().len();
    let mut total_square_count: usize = 0;

    for i in 0..rows {
        for j in 0..cols {
            if input[i][j] == '#' {
                let untilted_square_count = collect_all_possible_untilted_squares(i, j, &input);
                let tilted_square_count = collect_all_possible_tilted_squares(i, j, &input);

                total_square_count += untilted_square_count + tilted_square_count;
            }
        }
    }

    total_square_count
}

fn collect_all_possible_untilted_squares(curr_row: usize, curr_col: usize, input: &Vec<Vec<char>>) -> usize {
    let cols_length: usize = input.get(0).unwrap().len();
    let rows_length: usize = input.len();

    let mut count: usize = 0;
    let mut curr_distance: usize = 1;

    while (curr_row + curr_distance) < rows_length && (curr_col + curr_distance) < cols_length {
        let top_right: char = input[curr_row][curr_col + curr_distance];
        let bottom_left: char = input[curr_row + curr_distance][curr_col];
        let bottom_right: char = input[curr_row + curr_distance][curr_col + curr_distance];

        if top_right == '#' && bottom_left == '#' && bottom_right == '#' {
            count += 1;
        }

        curr_distance += 1;
    }

    count
}

fn collect_all_possible_tilted_squares(curr_row: usize, curr_col: usize, input: &Vec<Vec<char>>) -> usize {
    let cols_length: usize = input.get(0).unwrap().len();
    let rows_length: usize = input.len();

    let mut count: usize = 0;

    for distance in 2..rows_length.min(cols_length) {
        for i in 1..distance {
            let Some(tmp_distance) = distance.checked_sub(i) else {
                continue;
            };

            let top_right_x: usize = curr_row + i;
            let top_right_y: usize = curr_col + tmp_distance;
            let top_right: char = if top_right_x < rows_length && top_right_y < cols_length {
                input[top_right_x][top_right_y]
            } else {
                continue;
            };

            let bottom_left_x: usize = curr_row + tmp_distance;
            let Some(bottom_left_y) = curr_col.checked_sub(i) else {
                continue;
            };

            let bottom_left: char = if bottom_left_x < rows_length {
                input[bottom_left_x][bottom_left_y]
            } else {
                continue;
            };

            let bottom_right_x: usize = top_right_x + tmp_distance;
            let Some(bottom_right_y) = top_right_y.checked_sub(i) else {
                continue;
            };

            let bottom_right: char = if bottom_right_x < rows_length {
                input[bottom_right_x][bottom_right_y]
            } else {
                continue;
            };

            if top_right == '#' && bottom_left == '#' && bottom_right == '#' {
                count += 1;
            }
        }
    }

    count
}

fn clean_input(input: &str) -> Vec<Vec<char>> {
    input.lines()
        .map(|line| {
            line.chars()
                .collect::<Vec<char>>()
        })
        .collect::<Vec<Vec<char>>>()
}

fn main() {
    let input: String = read_input(3);
    let cleaned_input: Vec<Vec<char>> = clean_input(&input);
    let part1_result: usize = solve_part1(&cleaned_input);
    let part2_result: usize = solve_part2(&cleaned_input);

    println!("part1 result: {:?}", part1_result);
    println!("part2 result: {:?}", part2_result);

}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn solve_part1_v1() {
        let input = "#...#
.....
.....
.....
#...#";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v2() {
        let input = ".#..#
.....
.....
.#..#
.....";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v3() {
        let input = ".....
.....
.##..
.##..
.....";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v4() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v5() {
        let input = "#..#
.##.
.##.
#..#";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 2)
    }

    #[test]
    fn solve_part1_v6() {
        let input = "#...#
.....
..#.#
.....
#.#.#";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 2)
    }

    #[test]
    fn solve_part1_v7() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 2)
    }

    #[test]
    fn solve_part1_v8() {
        let input = ".##..
.##.#
.....
#.##.
..##.";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 2)
    }

    #[test]
    fn solve_part1_v9() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 5)
    }

    #[test]
    fn solve_part1_v10() {
        let input = "#####
#####
#####
#####
#####";

        let processed_input = clean_input(input);
        let result = solve_part1(&processed_input);
        assert_eq!(result, 30)
    }

    #[test]
    fn solve_part1_v11() {
        let input = ".#...
....#
.....
#....
...#.";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v12() {
        let input = "..#..
.....
#...#
.....
..#..";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v13() {
        let input = "....#..
.......
#......
.......
......#
.......
..#....";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 1)
    }

    #[test]
    fn solve_part1_v14() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 6)
    }

    #[test]
    fn solve_part1_v15() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 6)
    }

    #[test]
    fn solve_part1_v16() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 5)
    }

    #[test]
    fn solve_part1_v17() {
        let input = "#######
#######
#######
#######
#######
#######
#######";

        let processed_input = clean_input(input);
        let result = solve_part2(&processed_input);
        assert_eq!(result, 196)
    }

}