use std::collections::HashMap;

pub fn three(program: &str) -> usize {
    let grid: Vec<Vec<char>> = program.lines().map(|line| line.chars().collect()).collect();
    let mut pairs: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    let mut rectangles = 0;

    for (row_index, row) in grid.iter().enumerate() {
        let positions: Vec<usize> = row
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == '#')
            .map(|(i, _)| i)
            .collect();

        for i in 0..positions.len() {
            for j in (i + 1)..positions.len() {
                let pair = (positions[i], positions[j]);

                let rows = pairs.entry(pair).or_insert(Vec::new());

                for previous_row in rows.iter() {
                    let horizontal_distance = positions[j] - positions[i];
                    let vertical_distance = row_index - previous_row;
                    if horizontal_distance == vertical_distance {
                        rectangles += 1;
                    }
                }
                rows.push(row_index);
            }
        }
    }
    rectangles
}

pub fn three_part_two(program: &str) -> usize {
    let grid: Vec<Vec<char>> = program.lines().map(|line| line.chars().collect()).collect();
    let mut points = Vec::new();
    let mut midpoints: HashMap<(isize, isize), Vec<((isize, isize), (isize, isize))>> =
        HashMap::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if *cell == '#' {
                points.push((x as isize, y as isize));
            }
        }
    }
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let a = points[i];
            let b = points[j];
            let midpoint = (a.0 + b.0, a.1 + b.1);
            midpoints.entry(midpoint).or_insert(Vec::new()).push((a, b));
        }
    }
}

fn main() {
    let res_1 = three(include_str!("../../actual/3.txt"));
    println!("{}", res_1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one() {
        let result = three(include_str!("../../testfiles/3-p1-1.txt"));
        let result_two = three(include_str!("../../testfiles/3-p1-2.txt"));
        let result_three = three(include_str!("../../testfiles/3-p1-3.txt"));
        let result_four = three(include_str!("../../testfiles/3-p1-4.txt"));
        let result_five = three(include_str!("../../testfiles/3-p1-5.txt"));
        let result_six = three(include_str!("../../testfiles/3-p1-6.txt"));
        let result_seven = three(include_str!("../../testfiles/3-p1-7.txt"));
        assert_eq!(result, 1);
        assert_eq!(result_two, 1);
        assert_eq!(result_three, 1);
        assert_eq!(result_four, 1);
        assert_eq!(result_five, 2);
        assert_eq!(result_six, 5);
        assert_eq!(result_seven, 30);
    }
}
