use std::collections::HashMap;

pub fn one_value(contents: &str) -> Result<Vec<(i32, i32)>, Box<dyn std::error::Error>> {
    let mut valuemap = HashMap::new();
    for line in contents.lines() {
        let number = line.parse::<i32>()?;
        *valuemap.entry(number).or_insert(0) += 1;
    }

    let sorted: Vec<_> = valuemap
        .iter()
        .map(|(&number, &count)| (number, count))
        .collect();
    Ok(sorted)
}

pub fn one(contents: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let mut sorted = one_value(contents)?;
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    let top_three: Vec<_> = sorted.into_iter().take(3).collect();

    let result: i32 = top_three.iter().map(|(number, _count)| number).product();

    Ok(result)
}

pub fn one_part2(contents: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let mut sorted = one_value(contents)?;
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    let top_three: Vec<_> = sorted.into_iter().take(3).collect();

    let result: i32 = top_three.iter().map(|(number, _count)| number).product();
    Ok(result)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one() {
        let result = one(include_str!("../../testfiles/1.txt")).unwrap();
        assert_eq!(result, 186276);
    }
}
