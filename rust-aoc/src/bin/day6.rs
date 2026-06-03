use std::{
    collections::HashSet,
    fs,
    io::{BufReader, Bytes, Read},
    str::Lines,
};

fn main() -> anyhow::Result<()> {
    let test_input: String = fs::read_to_string("../testinputs/testinput6.txt")?;
    let input: String = fs::read_to_string("../inputs/input6.txt")?;

    let result = part2(&test_input);
    dbg!(result);

    // let x = get_calc("*")(10,10);
    // dbg!(x);

    Ok(())
}

fn part2(input: &String) -> u64 {
    let mut result = 0;
    let lines: Vec<&str> = input.lines().collect();
    dbg!(&lines);

    let indices: Vec<_> = lines
        .last()
        .unwrap()
        .char_indices()
        .filter(|(_, c)| !c.is_whitespace())
        .collect();
    dbg!(indices);

    result
}

fn part1(input: &String) -> u64 {
    let mut result = 0;
    let mut rows: Vec<Vec<&str>> = Vec::new();

    for line in input.lines() {
        let current_str: Vec<&str> = line.split_ascii_whitespace().collect();
        rows.push(current_str);
        // let current_str: Vec<&str> = line.split(" ").collect();
    }

    for i in 0..rows[0].len() {
        let mut column_result = 0;
        let str_op = rows[rows.len() - 1][i];
        if str_op == "*" {
            column_result = 1;
        }
        let calc_op = get_calc(str_op);
        for n in 0..rows.len() - 1 {
            let value_str = rows[n][i];
            let value_int: u64 = value_str.parse().unwrap();
            column_result = calc_op(column_result, value_int);
        }
        // dbg!(column_result);
        result += column_result;
    }
    result
}

fn get_calc(str_op: &str) -> fn(u64, u64) -> u64 {
    match str_op {
        "*" => |a, b| a * b,
        "+" => |a, b| a + b,
        _ => |_a, _b| 0,
    }
}
