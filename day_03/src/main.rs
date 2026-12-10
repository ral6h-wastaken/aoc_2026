use std::{fs::File, io::{BufReader, Read}};

fn main() {
    let mut input = String::new();

    BufReader::new(
        File::open("./resources/input.txt").unwrap()
    ).read_to_string(&mut input).unwrap();
    
    println!("Stage1: {}", stage1(&input));
    println!("Stage2: {}", stage2(&input));
}

fn stage1(map: &str) -> u64 {
    let mut count = 0;

    let map: Vec<Vec<usize>> = map.lines()
        .map(|l| l.trim())
        .map(parse_line)
        .collect();

    // println!("parsed map {map:?}");

    let lines = map.len();

    for current_line_idx in 0..lines {
        let line = map.get(current_line_idx).unwrap();
        let len = line.len();

        for i in 0..len {
            for j in i+1..len {
                let target_line = current_line_idx + (line[j] - line[i]);
                match map.get(target_line) {
                    Some(target_line) => {
                        //we have a square
                        if target_line.contains(&line[i]) 
                            && target_line.contains(&line[j]) {
                                count += 1
                        }
                    }
                    None => continue
                }
            }
        }
    }

    count
}

fn stage2(map: &str) -> u64 {
    // if we consider each point P = (x,y) we examine as the top-left corner of a potential square
    // given another point P_1 = (x1, y1) with x1 > x and y1 >= y
    // then those two points belong to at most one square, and we can determine the coordinates of
    // the other two corners P2 and P3,
    //
    //  let delta_y = y1 - y; 
    //  let delta_x = x1 - x; 
    //
    //  then P_2 = (x - delta_y, y + delta_x) and P_3 = (x1 - delta_y, y1 - delta_x)
    //
    //  P    P1
    //
    //
    //
    //  P2   P3
    //
    //  is a square
    //
    // At the same time, this way we exclude duplicates in the counting (x1 > x)
    
    let mut count = 0;

    let map: Vec<Vec<usize>> = map.lines()
        .map(|l| l.trim())
        .map(parse_line)
        .collect();

    // println!("parsed map {map:?}");

    let rows = map.len();

    for y in 0..rows {
        let row = &map[y];
        let ordinates = row.len();

        for j in 0..ordinates {
            let x = row[j];
            let p: (usize, usize) = (x, y);

            for y_1 in y..rows {
                let row_1 = &map[y_1];
                for x_1 in row_1.iter().filter(|x_1| x_1 > &&x) {
                    let p_1 = (*x_1, y_1);
                    
                    let other_corners = compute_corners(p, p_1);
                    let mut candidate = !other_corners.is_empty();

                    for (x, y) in other_corners {
                        if y >= rows 
                            || !map[y].contains(&x) {
                                candidate = false;
                        }
                    }

                    if candidate { count += 1 }
                    
                }
            }

        }
    }

    count
}

fn compute_corners((x, y): (usize, usize), (x_1, y_1): (usize, usize)) -> Vec<(usize, usize)> {
    assert!(x_1 > x && y_1 >= y);

    let delta_y = y_1 - y;
    let delta_x = x_1 - x;
    //
    // P_2 = (x - delta_y, y + delta_x) and P_3 = (x1 - delta_y, y1 - delta_x)
    if delta_y > x || delta_y > x_1 {
        vec![]
    } else {
        vec![(x - delta_y, y + delta_x), (x_1 - delta_y, y_1 + delta_x)]
    }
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
    use super::stage2;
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

    #[test]
    fn test_stage2() {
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
            ".#...
....#
.....
#....
...#.",

            1,
        );

        test_cases.insert(
            "..#..
.....
#...#
.....
..#..",
            1,
        );

        test_cases.insert(
            "....#..
.......
#......
.......
......#
.......
..#....",
            1,
        );

        test_cases.insert(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        );

        test_cases.insert(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        );

        test_cases.insert(
            "#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        );

        test_cases.insert(
            "#######
#######
#######
#######
#######
#######
#######",
            196,
        );

        test_cases.iter().for_each(|(&k, &v)| assert_eq!(stage2(k), v));
    }
}
