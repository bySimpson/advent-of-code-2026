pub mod barcodeColor;

use anyhow::Result;
use clap::Parser;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::string::String;
use std::time::Instant;
use crate::barcodeColor::BarcodeColor;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    path: String,
    #[arg(short, long)]
    debug: bool,
}

fn min_permut(c_row: &[BarcodeColor]) -> usize {
    let len = c_row.len();

    for perm in 1..=len {
        let mut slots: Vec<BarcodeColor> = vec![BarcodeColor::Any; perm];
        let mut ok = true;
        for (i, c_field) in c_row.iter().enumerate() {
            if c_field == &BarcodeColor::Any {
                continue;
            }
            let r = i % perm;
            if slots[r] == BarcodeColor::Any {
                slots[r] = *c_field;
            } else if slots[r] != *c_field {
                ok = false;
                break;
            }
        }
        if ok {
            return perm;
        }
    }
    unreachable!()
}

fn fold_min_permut(input: &Vec<Vec<BarcodeColor>>) -> usize {
    input.iter().fold(0, |acc, c_row| {
        acc + min_permut(&c_row)
    })
}

fn main() -> Result<()> {
    let total_time = Instant::now();

    let args = Args::parse();
    let parse_time = Instant::now();
    let file = File::open(args.path)?;
    let reader = BufReader::new(file);

    let mut input: Vec<Vec<BarcodeColor>> = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        let mut c_row = Vec::new();
        for c_char in line.chars() {
            c_row.push(BarcodeColor::from_char(&c_char))
        }
        input.push(c_row);
    }

    let parse_duration = parse_time.elapsed();
    let calc_time = Instant::now();
    let part1_time = Instant::now();

    let part_01 = fold_min_permut(&input);

    let part1_duration = part1_time.elapsed();

    let part2_time = Instant::now();

    let mut combined = Vec::new();
    for c_vec in input.iter() {
        combined.extend(c_vec.clone());
    }

    let part_02 = min_permut(&combined);



    let part2_duration = part2_time.elapsed();
    let calc_duration = calc_time.elapsed();
    let total_duration = total_time.elapsed();

    println!("Part 1 ({:?}): {}", part1_duration, part_01);
    println!("Part 2 ({:?}): {}", part2_duration, part_02);
    println!(
        "Perf - Total: {:?}, Parsing: {:?}, Calculation total: {:?}",
        total_duration, parse_duration, calc_duration
    );

    Ok(())
}
