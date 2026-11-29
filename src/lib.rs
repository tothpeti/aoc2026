use std::fs;

pub fn read_input(day: u8) -> String {
    let path: String = format!("inputs/day{day}.txt");
    fs::read_to_string(&path)
        .expect("Fail to read file")
}