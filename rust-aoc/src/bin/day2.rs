use std::fs::{self};

fn main() -> anyhow::Result<()> {
    let _ = part2();

    Ok(())
}

fn part1() -> anyhow::Result<()> {
    // let message: String = fs::read_to_string("../testinputs/input2.txt")?;
    let message: String = fs::read_to_string("../inputs/input2.txt")?;

    dbg!(&message);
    let result = calc(38593859);
    println!("result {}", result);
    let mut result_count = 0;

    let lines = message.lines();
    for line in lines {
        // let line = line.strip_suffix(',').unwrap();
        // println!("{}", line);
        let ids: Vec<&str> = line.split(",").collect();
        // println!("ids: {:?}", ids);
        for id in &ids {
            let id_range: Vec<&str> = id.split("-").collect();
            // print!("range: {:?}", id_range);
            if id_range.len() == 2 {
                let first = id_range[0].parse::<u64>()?;
                let last = id_range[1].parse::<u64>()?;
                for i in first..last + 1 {
                    let invalid = calc(i);
                    if invalid {
                        println!("invalid: {}", i);
                        result_count += i;
                    }
                }
            }
        }
    }
    println!("end: {}", result_count);
    Ok(())
}

fn part2() -> anyhow::Result<()> {
    // let message: String = fs::read_to_string("../testinputs/input2.txt")?;
    let message: String = fs::read_to_string("../inputs/input2.txt")?;

    dbg!(&message);
    let result = calc2(1111111);
    println!("result {:?}", result);
    let mut result_count = 0;

    let lines = message.lines();
    for line in lines {
        // let line = line.strip_suffix(',').unwrap();
        // println!("{}", line);
        let ids: Vec<&str> = line.split(",").collect();
        // println!("ids: {:?}", ids);
        for id in &ids {
            let id_range: Vec<&str> = id.split("-").collect();
            // print!("range: {:?}", id_range);
            if id_range.len() == 2 {
                let first = id_range[0].parse::<u64>()?;
                let last = id_range[1].parse::<u64>()?;
                for i in first..last + 1 {
                    let invalid = calc2(i);
                    if invalid {
                        // println!("invalid: {}", i);
                        result_count += i;
                    }
                }
            }
        }
    }
    println!("");
    println!("end: {}", result_count);
    Ok(())
}

fn calc(given: u64) -> bool {
    // use single array
    // let given = 1188511885;
    let mut i = given;
    let mut len = 0;
    while i > 0 {
        i = i / 10;
        len += 1;
    }
    // println!("len {}", len);
    if len % 2 == 1 {
        return false;
    }

    let mut invalid = true;
    let i = given;
    let mut n = 1;
    while n < len / 2 + 1 {
        // println!("{}", n);
        let left_div = u64::pow(10, len - n);
        let left_part = i / left_div;
        let left = left_part % 10;
        let right_div = u64::pow(10, (len / 2 + 1) - n);
        let right_part = i % right_div;
        let right = right_part / u64::pow(10, (len / 2) - n);
        // println!(
        //     "left {left}, leftdiv {left_div}, leftpart {left_part}, right {right}, rightdiv {right_div}, rightprat {right_part}"
        // );
        n += 1;
        if left != right {
            invalid = false;
        }
    }
    invalid
}

fn calc2(given: u64) -> bool {
    // let given = 2121212121;
    let mut i = given;

    let mut numbers: Vec<u64> = Vec::new();
    while i > 0 {
        numbers.push(i % 10);
        i = i / 10;
    }

    numbers.reverse();

    // dbg!(&numbers);

    let len = numbers.len();
    let mut walker = 1;

    while walker < len {
        let current_slice = &numbers[0..walker];
        let mut walker_chunk = walker;
        let mut pattern = true;
        while walker_chunk < len {
            if walker_chunk + walker > len {
                pattern = false;
                break;
            }
            let compare_slice = &numbers[walker_chunk..walker_chunk + walker];
            if current_slice != compare_slice {
                pattern = false;
                break;
            }
            walker_chunk += walker;
        }
        if pattern {
            return true;
        }
        walker += 1;
    }
    false
}
