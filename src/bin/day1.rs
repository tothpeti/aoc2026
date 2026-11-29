use aoc2026::read_input;

pub fn solve_part1() -> String {
    String::from("HEHE")
}

fn main() {
    let input = read_input(1);

    println!("{}", &input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let res = solve_part1();

        assert_eq!(res, "HEHE")
    }
}