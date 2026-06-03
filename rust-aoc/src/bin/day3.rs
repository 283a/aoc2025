use std::{fs, io::{Bytes, Read}};

fn main() -> anyhow::Result<()> {
    let test_input: String = fs::read_to_string("../testinputs/day3t.txt")?;
    let input: String = fs::read_to_string("../inputs/day3.txt")?;

    let lines: Vec<&str> = test_input.lines().collect();

    // let result = part2(lines)?;
    // println!("result: {}", result);
    let result = part2(lines);
    dbg!(result);

    Ok(())
}

fn part1(lines: Vec<&str>) -> u32{
    let mut result = 0;
    for line in lines {
        // println!("{}", line);
        let bytes = line.as_bytes();
        // println!("{:?}", bytes);
        let mut biggest_left: u8 = 0;
        let mut last_index = 0;
        for (i, byte) in bytes.iter().enumerate() {
            if i == bytes.len() - 1 {
                break;
            }
            if byte > &biggest_left {
                biggest_left = *byte;
                last_index = i;
            }
        }
        let mut biggest_right: u8 = 0;
        for byte in &bytes[last_index + 1..bytes.len()] {
            if byte > &biggest_right {
                biggest_right = *byte;
            }
        }
        // let left = (biggest_left - b'0') as u32;
        // let right = (biggest_right - b'0') as u32;
        let number = ((biggest_left - b'0') as u32) * 10 + (biggest_right - b'0') as u32;
        // dbg!((biggest_left- b'0') as u32);
        // dbg!((biggest_right- b'0') as u32);
        result += number;
    }
    result
}

fn part2(lines: Vec<&str>) -> u32{
    let mut result = 0;
    for line in lines {
        println!("{}", line);
        let bytes = line.as_bytes().to_vec();
        let result_numbers: Vec<u8> = Vec::with_capacity(12);
        // println!("{:?}", bytes);
        let mut biggest_left: u8 = 0;
        let mut last_index = 0;
        for (i, byte) in bytes.iter().enumerate() {
            if i == bytes.len() - 1 {
                break;
            }
            if byte > &biggest_left {
                biggest_left = *byte;
                last_index = i;
            }
        }
        let mut biggest_right: u8 = 0;
        for byte in &bytes[last_index + 1..bytes.len()] {
            if byte > &biggest_right {
                biggest_right = *byte;
            }
        }
        // let left = (biggest_left - b'0') as u32;
        // let right = (biggest_right - b'0') as u32;
        let number = ((biggest_left - b'0') as u32) * 10 + (biggest_right - b'0') as u32;
        // dbg!((biggest_left- b'0') as u32);
        // dbg!((biggest_right- b'0') as u32);
        result += number;        
    }
    result
}