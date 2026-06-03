use std::{
    collections::HashSet,
    fs,
    io::{BufReader, Bytes, Read},
    str::Lines,
};

fn main() -> anyhow::Result<()> {
    let test_input: String = fs::read_to_string("../testinputs/testinput5.txt")?;
    let input: String = fs::read_to_string("../inputs/input5.txt")?;

    let result = part2(&test_input);
    dbg!(result);

    Ok(())
}

fn part1(input: &String) -> u64 {
    let mut result = 0;

    let mut fresh: Vec<(u64, u64)> = Vec::new();
    let mut lines = input.lines();

    while let Some(line) = lines.next() {
        if line.is_empty() {
            break;
        }
        let mut numbers = line.split('-');
        let left = numbers.next().unwrap();
        let right = numbers.next().unwrap();
        let left_number: u64 = left.parse().unwrap();
        let right_number: u64 = right.parse().unwrap();
        fresh.push((left_number, right_number));
    }

    for line in lines {
        let number: u64 = line.parse().unwrap();
        for (lower, upper) in &fresh {
            if number >= *lower && number <= *upper {
                result += 1;
                break;
            }
        }
    }
    result
}

fn part2(input: &String) -> u64 {
    let mut result = 0;

    let mut fresh: Vec<(u64, u64)> = Vec::new();
    let mut lines = input.lines();

    while let Some(line) = lines.next() {
        if line.is_empty() {
            break;
        }
        let mut numbers = line.split('-');
        let left = numbers.next().unwrap();
        let right = numbers.next().unwrap();
        let left_number: u64 = left.parse().unwrap();
        let right_number: u64 = right.parse().unwrap();
        if let Some((left_new, right_new)) = get_bounds(&fresh, left_number, right_number) {
            fresh.push((left_new, right_new));
        }
    }
    println!("{:?}", fresh);
    result
}

fn get_bounds(fresh: &Vec<(u64, u64)>, left: u64, right: u64) -> Option<(u64, u64)> {
    let mut last_left: Option<u64> = None;
    let mut last_right: Option<u64> = None;
    dbg!(last_right, last_left);

    for (lower, upper) in fresh {
        // if last_lower <= *upper {
        //     dbg!(*upper);
        //     last_lower = *upper;
        //     if last_upper >= *lower {
        //         dbg!(*lower);
        //         last_upper = *lower;
        //     }
        // }
        if left < *upper {
            last_left = Some(*upper);
            dbg!(last_left);
        }
        if right < *lower {
            last_right = Some(*lower);
            dbg!(last_right);
        }
    }
    println!("{:?},{:?}", last_right, last_left);

    Some((left, right))
}
