#[path = "1.rs"]
mod day1;

use std::fmt::Display;
fn report<T: Display>(day: u32, part: Option<u32>, result: Result<T, Box<dyn std::error::Error>>) {
    let label = match part {
        Some(p) => format!("{day}-{p}."),
        None => format!("{day}."),
    };
    match result {
        Ok(value) => println!("{label} {value}"),
        Err(e) => eprintln!("{label}. error: {e}"),
    }
}

fn main() {
    report(1, None, day1::one(include_str!("../actual/1.txt")));
    report(1, Some(2), day1::one_part2(include_str!("../actual/1.txt")));
}
