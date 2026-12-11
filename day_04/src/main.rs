use std::{fs::File, io::{BufRead, BufReader}};

fn main() {
    let instructions: Vec<Vec<Instruction>> = BufReader::new(
        File::open("./resources/input.txt").unwrap()
    )
        .lines()
    .map(|l| l.unwrap())
    .map(|l| Instruction::parse_line(&l))
    .collect();

    let res1: usize = instructions.iter()
        .map(|ins| calculate_period(ins))
        .sum();

    println!("stage1: {res1}");
}

#[derive(Clone, Copy, Debug)]
enum Instruction {
    R,
    O,
    Y,
    G,
    B,
    V,
    ANY
}

impl Instruction {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Instruction::R, Instruction::R) | (Instruction::R, Instruction::ANY) => true,
            (Instruction::R, _) => false,
            (Instruction::O, Instruction::O) | (Instruction::O, Instruction::ANY) => true,
            (Instruction::O, _) => false,
            (Instruction::Y, Instruction::Y) | (Instruction::Y, Instruction::ANY) => true,
            (Instruction::Y, _) => false,
            (Instruction::G, Instruction::G) | (Instruction::G, Instruction::ANY) => true,
            (Instruction::G, _) => false,
            (Instruction::B, Instruction::B) | (Instruction::B, Instruction::ANY) => true,
            (Instruction::B, _) => false,
            (Instruction::V, Instruction::V) | (Instruction::V, Instruction::ANY) => true,
            (Instruction::V, _) => false,
            (Instruction::ANY, _) => true,
        }
    }
}

fn calculate_period(instructions: &[Instruction]) -> usize {
    // we start with guess = instructions[0]
    // check => ins = instructions[i] ?= guess[i mod guess.len] if yes and if the tested element in guess is ANY, we replace it with ins,
    // else we reset guess to be instructions[.. guess.len + 1] and start over
    //
    // when we don't have anymore instruction to test and the guess is valid
    // then we return cur.len

    let mut idx = 0;

    let res = 'guess_loop: loop {
        let mut guess: Vec<Instruction> = Vec::new();

        for ins in 0..=idx {
            guess.push(instructions[ins]);
        }

        for (i, current) in instructions.iter().enumerate() {
            let tested_idx = i.rem_euclid(guess.len());

            if current.matches(&guess[tested_idx]) {
                if let Instruction::ANY = guess[tested_idx] {
                    guess[tested_idx] = current.clone();
                }
            } else {
                // check failed, we reset the guess and start over with the guess loop
                idx += 1;
                continue 'guess_loop;
            }
        }

        //if we arrive here it means that every test succeeded and guess is a valid period
        break guess.len();
    };

    res
}

impl TryFrom<char> for Instruction {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            '?' => Ok(Self::ANY),
            other => Err(format!("Invalid instruction {}", other)),
        }
    }
}

impl Instruction {
    fn parse_line(line: &str) -> Vec<Instruction> {
        line.chars()
            .map(|c| Instruction::try_from(c).unwrap())
            .collect()
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use super::Instruction;
    use super::calculate_period;

    #[test]
    fn test_calculate_period() {
        let mut test_cases = HashMap::new();

        test_cases.insert("rgbrgbrgbr", 3);
        test_cases.insert("?rv", 2);
        test_cases.insert("o??v???y", 5);
        test_cases.insert("??bg?v??", 4);
        test_cases.insert("??b?????", 1);
        test_cases.insert("???", 1);

        test_cases.iter().for_each(|(&input, &value)| assert_eq!(calculate_period(&Instruction::parse_line(input)), value));
    }
}
