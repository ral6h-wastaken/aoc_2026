use std::{cmp::Ordering, collections::HashMap, fs::File, io::{BufRead as _, BufReader}};

fn main() {
    let input: Vec<u64> = File::open("./resources/input.txt")
        .map(BufReader::new)
        .expect("could not open input file")
        .lines()
        .map(|l| l.expect("invalid line"))
        .map(|l| l.parse::<u64>().expect("invalid id"))
        .collect();

    let result_one = stage_one(input.clone());
    println!("stage1: {result_one}");

    let result_two = stage_two(input);
    println!("stage2: {result_two}")
}

fn stage_one(input: Vec<u64>) -> u64 {
    let mut counts = HashMap::<u64, u64>::new();

    input.iter()
        .for_each(|id| {
            *(counts.entry(*id).or_insert(0)) += 1
        });

    let mut counts = counts.iter()
        .map(|(&k, &v)| (k, v))
        .collect::<Vec<(u64, u64)>>();

    counts.sort_by(|(_, n1), (_, n2)| Ordering::reverse(n1.cmp(n2)));

    counts.iter().take(3).fold(1, |state, (next, _)| state.saturating_mul(*next))
}

fn stage_two(input: Vec<u64>) -> u64 {
    let mut counts = HashMap::<u64, u64>::new();

    input.iter()
        .for_each(|id| {
            *(counts.entry(*id).or_insert(0)) += 1
        });

    let mut counts = counts.iter()
        .map(|(&k, &v)| (k, v))
        .collect::<Vec<(u64, u64)>>();

    counts.sort_by(|(_, n1), (_, n2)| n1.cmp(n2));
    counts.iter().take(3).fold(1, |state, (next, _)| state.saturating_mul(*next))
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test_stage1() {
        let answer = 186276;
        let ids = vec![
            57,
            57,
            55,
            57,
            76,
            78,
            57,
            45,
            43,
            78,
            43,
            76,
            43,
            78,
            57,
            45,
            57,
            76,
            43,
            43,
            76,
        ];

        assert_eq!(stage_one(ids), answer)
    }

    #[test]
    fn test_stage2() {
        let answer = 193050;
        let ids = vec![
            57,
            57,
            55,
            57,
            76,
            78,
            57,
            45,
            43,
            78,
            43,
            76,
            43,
            78,
            57,
            45,
            57,
            76,
            43,
            43,
            76,
        ];

        assert_eq!(stage_two(ids), answer)
    }
}

