use std::{
    fs::{self},
    str::Lines,
};

fn main() -> anyhow::Result<()> {
    let message: String = fs::read_to_string("testinput1.txt")?;

    let lines = message.lines();

    let result = part2(lines)?;
    println!("result: {}", result);

    Ok(())
}

fn part1(lines: Lines<'_>) -> anyhow::Result<i32> {
    let mut current_dial = 50;
    let mut count_zero = 0;
    for line in lines {
        let (direction, distance) = line.split_at(1);
        let distance = distance.parse::<i32>()?;

        if direction == "R" {
            current_dial = rotate_distance(current_dial, distance, inc_dial);
        } else {
            current_dial = rotate_distance(current_dial, distance, dec_dial);
        }
        if current_dial == 0 {
            count_zero += 1;
        }
    }
    Ok(count_zero)
}

fn part2(lines: Lines<'_>) -> anyhow::Result<i32> {
    let mut current_dial = 50;
    let mut count_zero = 0;
    for line in lines {
        let (direction, distance) = line.split_at(1);
        let distance = distance.parse::<i32>()?;

        if direction == "R" {
            for _ in 0..distance {
                current_dial = inc_dial(current_dial);
                if current_dial == 0 {
                    count_zero += 1;
                }
            }
        } else {
            for _ in 0..distance {
                current_dial = dec_dial(current_dial);
                if current_dial == 0 {
                    count_zero += 1;
                }
            }
        }
    }
    Ok(count_zero)
}

fn inc_dial(mut dial: i32) -> i32 {
    dial += 1;
    if dial == 100 {
        return 0;
    }
    dial
}

fn dec_dial(mut dial: i32) -> i32 {
    dial -= 1;
    if dial == -1 {
        return 99;
    }
    dial
}

fn rotate_distance(mut current_dial: i32, distance: i32, f: fn(i32) -> i32) -> i32 {
    for _ in 0..distance {
        current_dial = f(current_dial);
    }
    current_dial
}
