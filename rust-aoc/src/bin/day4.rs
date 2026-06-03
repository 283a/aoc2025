use std::{
    fs,
    io::{BufReader, Bytes, Read},
    str::Lines,
};

const point_char: u8 = 64;
const at_char: u8 = 46;

fn main() -> anyhow::Result<()> {
    let test_input: String = fs::read_to_string("../testinputs/day4.txt")?;
    let input: String = fs::read_to_string("../inputs/day4.txt")?;
    let mut input_bytes = fs::read("../testinputs/day4.txt")?;
    dbg!(&input_bytes, b'\r', b'\n');

    // windows uses CRLF = \r\n compared to all others linux/macOS LF = \n
    // LF = line feed , CR = carriage return
    // CR is a 40 year old legacy feature teletypes used CR (go to column 0) then LF (move down)
    // CP/M copied older teletype, Windows copied DOS
    // so windows created txt files only normalize endings
    input_bytes.retain(|b| *b != b'\r');
    let lines: Vec<&mut [u8]> = input_bytes.split_mut(|b| *b == b'\n').collect();
    dbg!(&lines);
    let result = part1(&test_input);
    dbg!(result);

    let result2 = part2(&lines);
    dbg!(result2);

    Ok(())
}

fn part2(input: &[&mut [u8]]) -> u32 {
    let mut result = 0;

    for i in 0..input.len() {
        for j in 0..input[i].len() {
            let count = count_around2(input,i,j);
            if count < 4 {
                result += 1;
            }
        }
    }

    result
}

fn count_around2(input: &[&mut [u8]], row: usize, col: usize) -> u32 {
    let mut count = 0;

    let deltas = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    for (dr, dc) in deltas {
        let rr = row as isize + dr;
        let cc = col as isize - dc;
        if rr < 0 || cc < 0 {
            continue;
        }
        let (rr, cc) = (rr as usize, cc as usize);

        if let Some(&b) = input.get(rr).and_then(|line| line.get(cc)) {
            if b == b'@' {
                count += 1;
            }
        }
    }

    count
}

fn part1(input: &str) -> u32 {
    let mut result = 0;
    let lines = input.lines();

    let mut above: Option<&[u8]> = None;
    let mut middle: Option<&[u8]> = None;
    let mut below: Option<&[u8]> = None;

    for (i, line) in lines.enumerate() {
        let bytes = line.as_bytes();
        println!("{:?}", bytes);
        above = middle;
        middle = below;
        below = Some(bytes);
        if let Some(mid) = middle {
            for (j, b) in mid.iter().enumerate() {
                if *b == b'@' {
                    let count = count_around(above, middle, below, j);
                    println!("row: {}, col {}, found {}", i, j, b);
                    if count < 4 {
                        result += 1;
                    }
                }
            }
        }
    }
    if let Some(below_row) = below {
        for (j, b) in below_row.iter().enumerate() {
            if *b == b'@' {
                let count = count_around(middle, below, None, j);
                println!("col {}, found {}", j, b);
                if count < 4 {
                    result += 1;
                }
            }
        }
    }
    result
}

fn count_around(
    above: Option<&[u8]>,
    middle: Option<&[u8]>,
    below: Option<&[u8]>,
    column: usize,
) -> u32 {
    let mut count = 0;

    if let Some(above_row) = above {
        if let Some(&c) = above_row.get(column) {
            if c == b'@' {
                count += 1;
            }
        }
        if column > 0 {
            if let Some(&c) = above_row.get(column - 1) {
                if c == b'@' {
                    count += 1;
                }
            }
        }
        if let Some(&c) = above_row.get(column + 1) {
            if c == b'@' {
                count += 1;
            }
        }
    }

    if let Some(middle_row) = middle {
        if column > 0 {
            if let Some(&c) = middle_row.get(column - 1) {
                if c == b'@' {
                    count += 1;
                }
            }
        }
        if let Some(&c) = middle_row.get(column + 1) {
            if c == b'@' {
                count += 1;
            }
        }
    }

    if let Some(below_row) = below {
        if let Some(&c) = below_row.get(column) {
            if c == b'@' {
                count += 1;
            }
        }
        if column > 0 {
            if let Some(&c) = below_row.get(column - 1) {
                if c == b'@' {
                    count += 1;
                }
            }
        }
        if let Some(&c) = below_row.get(column + 1) {
            if c == b'@' {
                count += 1;
            }
        }
    }
    count
}
