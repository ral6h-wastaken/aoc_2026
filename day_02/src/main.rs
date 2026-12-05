use std::fs::File;
use std::io::{BufReader, Read as _};
use std::ops::Sub;

fn main() {
    let mut buf = String::new();
    BufReader::new(File::open("./resources/input.txt").unwrap()).read_to_string(&mut buf).unwrap();

    println!("Stage1 {}", stage1(buf.trim()));
    println!("Stage2 {}", stage2(buf.trim()));
}

#[derive(Debug, Clone)]
enum Position {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl TryFrom<char> for Position {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            other => Err(format!("Invalid command {}", other)),
        }
    }
}

impl Position {
    fn pos(&self) -> i8 {
        match self {
            Position::R => 0,
            Position::O => 1,
            Position::Y => 2,
            Position::G => 3,
            Position::B => 4,
            Position::V => 5,
        }
    }

    fn ord(&self) -> u8 {
        match self {
        Position::O => 1,
        Position::Y => 2,
        Position::G => 3,
        Position::B => 4,
        Position::V => 5,
        Position::R => 6,
        }
    }
}

impl Sub for Position {
    type Output = i8;

    fn sub(self, rhs: Self) -> Self::Output {
        match (self.pos() - rhs.pos()).rem_euclid(6) {
            0 => 6,
            other => other,
        }
    }
}

fn stage1(cmd: &str) -> u64 {
    let mut current_state = Position::R;
    let mut total_length = 0;

    for c in cmd.chars() {
        let c = Position::try_from(c).unwrap();
        total_length += (c.clone() - current_state) as u64;
        current_state = c;
    }
    
    total_length
}

fn stage2(cmd: &str) -> u64 {
    let mut current_state = Position::R;
    let mut total_length = 0;
    
    let mut positions = cmd.chars()
        .map(|c| Position::try_from(c).unwrap())
        .collect::<Vec<Position>>();

    positions.sort_by(|first, second| second.ord().cmp(&first.ord()));

    //println!("rearranged positions: {positions:?}");

    for p in positions {
        total_length += (p.clone() - current_state) as u64;
        current_state = p;
    }

    total_length
}

#[cfg(test)]
mod test {
    use super::stage1;
    use super::stage2;
    use std::collections::HashMap;

    #[test]
    fn test_stage1() {
        let mut test_cases = HashMap::<&str, u64>::new();

        test_cases.insert("obbvb", 16);
        test_cases.insert("roygbv", 11);
        test_cases.insert("vbgyor", 30);
        test_cases.insert("vvvvvv", 35);

        test_cases
            .iter()
            .for_each(|(&cmd, &res)| assert_eq!(stage1(cmd), res));
    }

    #[test]
    fn test_stage2() {
        let mut test_cases = HashMap::<&str, u64>::new();

        test_cases.insert("rybryb", 32);
        test_cases.insert("vrvbvg", 33);
        test_cases.insert("groovyyoyo", 55);
        test_cases.insert("roygbvroygbvroygbv", 103);

        test_cases
            .iter()
            .for_each(|(&cmd, &res)| assert_eq!(stage2(cmd), res));
    }
}
