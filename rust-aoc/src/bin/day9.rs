use core::num;
use std::{
    collections::HashSet,
    fs,
    io::{BufReader, Bytes, Read},
    str::Lines,
};

fn main() -> anyhow::Result<()> {
    let test_input: String = fs::read_to_string("../testinputs/testinput9.txt")?;
    let input: String = fs::read_to_string("../inputs/input9.txt")?;

    let result = part1(&input);
    dbg!(result);

    Ok(())
}

fn part1(input: &String) -> f64 {
    let lines: Vec<&str> = input.lines().collect();

    let red_tiles: Vec<_> = lines
        .iter()
        .map(|line| {
            let mut parts = line.split(",");
            let a = parts.next().unwrap().parse::<f64>().unwrap();
            let b = parts.next().unwrap().parse::<f64>().unwrap();

            (a, b)
        })
        .collect();

    dbg!(&red_tiles);

    let mut largest_area = 0.0;

    for tile_corner in &red_tiles {
        for other_tile_corner in &red_tiles {
            let norm_x = (other_tile_corner.0 - tile_corner.0).abs() + 1.0;
            let norm_y = (other_tile_corner.1 - tile_corner.1).abs() + 1.0;
            let area = norm_x * norm_y;
            if area > largest_area {
                largest_area = area;
                dbg!(tile_corner, other_tile_corner, largest_area);
            }
        }
    }
    largest_area
}
