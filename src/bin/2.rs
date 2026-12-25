pub fn two(program: &str, base: &str) -> usize {
    let mut current: char = 'r';
    let program_cars: Vec<char> = program.chars().collect();
    let mut distance: usize = 0;
    for next_char in program_cars {
        if next_char == '\n' {
            break;
        }
        if next_char == current {
            distance += base.len();
            continue;
        }
        let current_pos = base
            .chars()
            .position(|c| c == current)
            .expect(&format!("Could not find next_char: {current:?}"));
        let next_pos = base
            .chars()
            .position(|c| c == next_char)
            .expect(&format!("Could not find next_char: {next_char:?}"));
        if next_pos < current_pos {
            distance += base.len() + next_pos - current_pos;
        } else {
            distance += next_pos - current_pos;
        }

        current = next_char;
    }
    println!("{distance}");
    distance
}

pub fn two_part_two(program: &str, base: &str) -> String {
    let mut res = String::new();
    let mut base = base.to_string();
    let first = base.remove(0);
    for c in program.chars() {
        if c == first {
            res.push(c);
        }
    }
    for c in base.chars().rev() {
        for p in program.chars() {
            if p == c {
                res.push(p)
            }
        }
    }
    res
}
fn main() {
    let input = include_str!("../../actual/2.txt");
    let input2 = include_str!("../../actual/2.txt");
    two(input, "roygbv");
    two(&two_part_two(input, "roygbv").as_str(), "roygbv");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two() {
        let result_one = two("roygbv", "roygbv");
        let result_two = two("vbgyor", "roygbv");
        let result_three = two("vvvvvv", "roygbv");
        assert_eq!(result_one, 11);
        assert_eq!(result_two, 30);
        assert_eq!(result_three, 35);
    }

    #[test]
    fn test_two_parttwo() {
        let result_one = two_part_two("vrvbvg", "roygbv");
        let result_two = two(&two_part_two("groovyyoyo", "roygbv").as_str(), "roygbv");
        let result_three = two(
            &two_part_two("roygbvroygbvroygbv", "roygbv").as_str(),
            "roygbv",
        );
        assert_eq!(result_one, "rvvvbg");
        assert_eq!(result_two, 55);
        assert_eq!(result_three, 103);
    }
}
