use std::{
    collections::HashSet,
    f64, fs,
    io::{BufReader, Bytes, Read},
    str::Lines,
};

#[derive(Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
    z: f64,
}

impl Point {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    fn euc_dist(&self, point: &Point) -> f64 {
        let dx = self.x - point.x;
        let dy = self.y - point.y;
        let dz = self.z - point.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

fn main() -> anyhow::Result<()> {
    let test_input: String = fs::read_to_string("../testinputs/testinput7.txt")?;
    let input: String = fs::read_to_string("../inputs/input6.txt")?;

    let result = part1(&test_input);
    dbg!(result);

    // let x = get_calc("*")(10,10);
    // dbg!(x);

    Ok(())
}

fn part1(input: &String) -> u64 {
    let mut result = 0;
    let lines: Vec<&str> = input.lines().collect();

    let points: Vec<Point> = lines
        .iter()
        .map(|line| {
            line.split(",")
                .map(|value| value.parse::<f64>().unwrap())
                .collect::<Vec<f64>>()
        })
        .map(|f| Point {
            x: f[0],
            y: f[1],
            z: f[2],
        })
        .collect();

    dbg!(&points);

    // calc all distances sort them then put in circurts

    let circuits: Vec<Vec<Point>> = Vec::new();

    let mut counter = 0;

    while counter < points.len() {
        let mut smallest_dist: f64 = f64::MAX;
        let mut closest_neighbor: &Point = &Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };

        let point = &points[counter];

        for other_point in &points {
            if point == other_point {
                continue;
            }
            let current_smallest_dist = point.euc_dist(other_point);
            if current_smallest_dist < smallest_dist {
                if !circuits.iter().any(|f| f.contains(other_point)){
                    continue;
                }
                smallest_dist = current_smallest_dist;
                closest_neighbor = other_point;
            }
        }
        dbg!(closest_neighbor);
        // for circuit in circuits {
        //     if circuit.contains(other_point){
        //         break;
        //     }
        // }
        counter += 1;
        break;
    }

    result
}
