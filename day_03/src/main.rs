use std::{fs::File, io::{BufReader, Read}};

fn main() {
    let mut input = String::new();

    BufReader::new(
        File::open("./resources/input.txt").unwrap()
    ).read_to_string(&mut input).unwrap();
    
    println!("Stage1: {}", stage1(&input));
}

fn stage1(map: &str) -> u64 {
    let mut count = 0;

    let map: Vec<Vec<usize>> = map.lines()
        .map(|l| l.trim())
        .map(parse_line)
        .collect();

    println!("parsed map {map:?}");

    let lines = map.len();

    for current_line_idx in 0..lines {
        let line = dbg!(map.get(current_line_idx).unwrap());
        let len = dbg!(line.len());

        for i in 0..len {
            for j in i+1..len {
                let target_line = dbg!(current_line_idx + (line[j] - line[i]));
                match map.get(target_line) {
                    Some(target_line) => {
                        //we have a square
                        if dbg!(target_line).contains(&line[i]) 
                            && target_line.contains(&line[j]) {
                                dbg!(count += 1)
                        }
                    }
                    None => continue
                }
            }
        }
    }

    count
}

fn parse_line(line: &str) -> Vec<usize> {
    let mut res = Vec::new();
    line.chars().enumerate()
        .filter(|(_, c)| *c == '#')
        .for_each(|(i, _)| res.push(i));

    res
}

#[cfg(test)]
mod test {
    use super::stage1;
    use std::collections::HashMap;

    #[test]
    fn test_stage1() {
        let mut test_cases = HashMap::new();

        test_cases.insert(
            "#...#
.....
.....
.....
#...#",
            1,
        );

        test_cases.insert(
            ".#..#
.....
.....
.#..#
.....",
            1,
        );

        test_cases.insert(
            ".....
.....
.##..
.##..
.....",
            1,
        );

        test_cases.insert(
            "#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        );

        test_cases.insert(
            "#..#
.##.
.##.
#..#",
            2,
        );

        test_cases.insert(
            "#...#
.....
..#.#
.....
#.#.#",
            2,
        );

        test_cases.insert(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        );

        test_cases.insert(
            "#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        );

        test_cases.insert(
            "#####
#####
#####
#####
#####",
            30,
        );

        test_cases.iter().for_each(|(&k, &v)| assert_eq!(stage1(k), v));
    }
}
