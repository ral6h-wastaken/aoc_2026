use std::fs::File;
use std::io::{BufReader, Read as _};
use std::ops::Sub;

fn main() {
    let mut buf = String::new();
    BufReader::new(File::open("./resources/input.txt").unwrap()).read_to_string(&mut buf).unwrap();

    println!("Stage1 {}", stage1(buf.trim()));
}

#[derive(Clone)]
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
    fn ordinal(&self) -> i8 {
        match self {
            Position::R => 0,
            Position::O => 1,
            Position::Y => 2,
            Position::G => 3,
            Position::B => 4,
            Position::V => 5,
        }
    }
}

impl Sub for Position {
    type Output = i8;

    fn sub(self, rhs: Self) -> Self::Output {
        match (self.ordinal() - rhs.ordinal()).rem_euclid(6) {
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

#[cfg(test)]
mod test {
    use super::stage1;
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
}
