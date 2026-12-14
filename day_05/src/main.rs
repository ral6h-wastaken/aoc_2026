use std::{collections::HashSet, fs::File, io::{BufRead, BufReader}, str::FromStr};

fn main() {
    let res = 7 / 10;
    println!("{res}");

    let mut input = String::new();
    BufReader::new(File::open("./resources/input.txt").unwrap()).read_line(&mut input).unwrap();

    let instructions = parse_instructions(&input).unwrap();
    let res1 = stage1(&instructions);

    println!("Stage1: {res1}");

    let res2 = stage2(&instructions);

    println!("Stage2: {res2}");
}

fn stage1(instructions: &[Instruction]) -> usize {
    let mut unique_results: HashSet<usize> = HashSet::new();

    for ins1 in instructions {
        for ins2 in instructions {
            for ins3 in instructions {
                unique_results.insert(apply_instructions(&[*ins1, *ins2, *ins3]));
            }
        }
    }

    unique_results.iter().sum()
}

fn stage2(instructions: &[Instruction]) -> usize {
    let mut unique_results: HashSet<usize> = HashSet::new();
    unique_results.insert(0);   //the initial state, it can always* be obtained
                                //* -> assuming we always have access to a non-append button :)

    //the idea is that we compute all the possible values which can be obtained by combining 1, 2,
    //3, ... , n instructions
    //
    //if at step n+1 no new values were produced then we stop, since no new values can be obtained
    //(all the possible states have been reached at step n and applying any instruction would
    //produce a value we already have seen

    loop {
        let mut newly_added = 0;

        for instruction in instructions.iter() {
            let mut newly_produced = HashSet::new();

            unique_results.iter()
                .map(|state| apply_instruction(instruction, *state))
                .for_each(|res| {
                    newly_produced.insert(res);
                });

            for new in newly_produced.iter() {
                let added = unique_results.insert(*new);
                if added { newly_added += 1 }
            }
        }

        if newly_added == 0 { break; }
    }

    unique_results.iter().sum()
}

fn parse_instructions(literal: &str) -> Result<Vec<Instruction>, String> {
    literal.split_whitespace().map(Instruction::from_str).collect()
}

fn apply_instructions(instructions: &[Instruction]) -> usize {
    let mut res = 0_usize;
    
    for &instruction in instructions {
        res = apply_instruction(&instruction, res);
    }

    res
}

fn apply_instruction(instruction: &Instruction, res: usize) -> usize {

        let new_res = match instruction {
            Instruction::Append { n } => res * 10 + (*n as usize),
            Instruction::Multiply { n } => res * *n as usize,
            Instruction::Divide { n } => res / *n as usize,
            Instruction::Swap { source, target } => {
                let digits = match res {
                    i if i < 10 => 1,
                    i if i < 100 => 2,
                    i if i < 1000 => 3,
                    i if i < 10000 => 4,
                    _ => panic!()
                };

                let old_res = res;
                let mut res = 0;

                for i in 0..digits {
                    // 123 -> 0th digit 3 = (123 % 10^1) / 10^0
                    // 123 -> 1st digit 2 = (123 % 10^2) / 10^1
                    // 123 -> 2nd digit 1 = (123 % 10^3) / 10^2

                    let modulus = 10_usize.pow(i+1);
                    let position = 10_usize.pow(i);

                    let digit = (old_res % modulus) / position;
                    if digit == (*source as usize) {
                        res += (*target as usize) * position;
                    } else {
                        res += digit * position;
                    }
                }

                res
            }, 
            Instruction::Octal => {
                //17 = 8*2 + 1
                //2 = 8*0 + 2
                //
                //(21)_8 = 2*8^1 + 1*8^0 = 16 + 1 = 17
                
                let mut dividend = res;

                let mut counter = 0;
                let mut res = 0;

                loop {
                    res += dividend.rem_euclid(8) * 10_usize.pow(counter);

                    if dividend / 8 == 0 { break }

                    dividend /= 8;
                    counter += 1;
                }

                res
            }
            Instruction::Backspace => res / 10
        };

        if new_res >= 10_000 { res } else { new_res }
}

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
enum Instruction {
    Append { n: u8 },
    Multiply { n: u8 },
    Divide { n: u8 },
    Swap { source: u8, target: u8 },
    Octal,
    Backspace,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(trimmed) = s.strip_prefix("[").and_then(|part| part.strip_suffix("]")) {
            match trimmed.len() {
                1 => {
                    let n = trimmed
                        .parse::<u8>()
                        .map_err(|_| format!("Invalid Append instruction {}", s))?;
                    Ok(Self::Append { n })
                }
                2 => match trimmed.chars().nth(0).unwrap() {
                    '*' => {
                        let n = trimmed.chars().nth(1).unwrap();
                        let n = n.to_string()
                            .parse::<u8>()
                            .map_err(|_| format!("Invalid Multiply instruction {}", s))?;
                        Ok(Self::Multiply { n })
                    }
                    '/' => {
                        let n = trimmed.chars().nth(1).unwrap();
                        let n = n.to_string()
                            .parse::<u8>()
                            .map_err(|_| format!("Invalid Divide instruction {}", s))?;
                        Ok(Self::Divide { n })
                    }
                    _ => Err(format!("Invalid instruction literal {}", s)),
                },
                3 => {
                    if trimmed == "oct" {
                        Ok(Self::Octal)
                    } else {
                        Err(format!("Invalid instruction literal {}", s))
                    }
                }
                4 => match trimmed {
                    "bksp" => Ok(Self::Backspace),
                    _ => {
                        if let Some(1) = trimmed.find("->") {
                            let source = trimmed.chars().nth(0).unwrap()
                                .to_string()
                                .parse::<u8>()
                                .map_err(|_| format!("Invalid Swap instruction {}", s))?;

                            let target = trimmed.chars().nth(3).unwrap()
                                .to_string()
                                .parse::<u8>()
                                .map_err(|_| format!("Invalid Swap instruction {}", s))?;

                            Ok(Self::Swap { source, target })
                        } else {
                            Err(format!("Invalid instruction literal {}", s))
                        }
                    }
                },
                _ => Err(format!("Invalid instruction literal {}", s)),
            }
        } else {
            Err(format!("Invalid instruction literal {}", s))
        }
    }
}

#[cfg(test)]
mod test {

    use std::collections::HashMap;

    use super::*;

    #[test]
    fn test_parse_single_instruction() {
        vec![
            ("[4]", Instruction::Append { n: 4 }),
            ("[*9]", Instruction::Multiply { n: 9 }),
            ("[/7]", Instruction::Divide { n: 7 }),
            ("[2->3]", Instruction::Swap { source: 2, target: 3 }),
            ("[oct]", Instruction::Octal),
            ("[bksp]", Instruction::Backspace)
        ].iter()
        .for_each(|(s, res)| assert_eq!(Instruction::from_str(s).unwrap(), *res));
    }

    #[test]
    fn test_parse_instructions() {
        let res = vec![
            Instruction::Append { n: 4 },
            Instruction::Multiply { n: 9 },
            Instruction::Divide { n: 7 },
            Instruction::Swap {
                source: 2,
                target: 3,
            },
            Instruction::Octal,
            Instruction::Backspace,
        ];

        let lit = "[4] [*9] [/7] [2->3] [oct] [bksp]";

        assert_eq!(parse_instructions(lit).unwrap(), res)
    }

    #[test]
    fn test_compute_instructions() {
        let test_cases = vec![
            ("[0->7] [bksp] [bksp]", 0),
            ("[9] [oct] [bksp]", 1),
            ("[9] [/2] [/2]", 2),
            ("[9] [/2]", 4),
            ("[9] [oct] [/2]", 5),
            ("[9] [*9] [bksp]", 8),
            ("[9]", 9),
            ("[9] [oct]", 11),
            ("[9] [oct] [oct]", 13),
            ("[9] [/2] [*9]", 36),
            ("[9] [*9] [/2]", 40),
            ("[9] [9] [/2]", 49),
            ("[9] [*9]", 81),
            ("[9] [*9] [1->9]", 89),
            ("[9] [9]", 99),
            ("[9] [oct] [9]", 119),
            ("[9] [*9] [oct]", 121),
            ("[9] [9] [oct]", 143),
            ("[9] [*9] [*9]", 729),
            ("[9] [*9] [9]", 819),
            ("[9] [9] [*9]", 891),
            ("[9] [9] [9]", 999),
        ]
        .into_iter()
        .map(|(s, res)| (parse_instructions(s).unwrap(), res))
        .collect::<HashMap<Vec<Instruction>, usize>>();

        test_cases
            .iter()
            .for_each(|(k, &res)| assert_eq!(apply_instructions(k), res));
    }

    #[test]
    fn test_stage1() {
        let instructions = parse_instructions("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();

        assert_eq!(stage1(&instructions), 4268);
    }

    #[test]
    fn test_stage2() {
        let instructions = parse_instructions("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();

        assert_eq!(stage2(&instructions), 35332647);
    }

}
