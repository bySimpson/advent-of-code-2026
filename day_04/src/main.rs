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

    let part_01 = input.iter().fold(0, |acc, c_row| {
        println!("Working on {:?}", c_row);
        let len = c_row.len();
        let colors_used = c_row.iter().filter(|e| **e != BarcodeColor::Any).collect::<HashSet<&BarcodeColor>>();
        if colors_used.len() <= 1 {
            // single color used / only any. Solution always one
            println!("First: {}", 1);
            acc + 1
        } else {
            'outer: for i in colors_used.len()..=len {
                let mut found = false;
                colors_used.iter().permutations(i).for_each(|c| {
                    println!("Found color: {:?}", c);
                    let mut pattern = c.iter().cycle();
                    let mut c_found = true;
                    'inner: for c_color in c_row.iter() {
                        let c_pattern_color = pattern.next().unwrap();
                        if c_color != **c_pattern_color && *c_color != BarcodeColor::Any {
                            c_found = false;
                            break 'inner;
                        }
                    }
                    if c_found {
                        found = true;
                        println!("HAHA");
                    }
                });
                if found {
                    println!("Middle: {}", i);
                    return acc + i;
                }
            }
            println!("End: {}", acc);
            return acc;
        }
    });

    let part1_duration = part1_time.elapsed();

    let part2_time = Instant::now();
    let mut part_02 = 0;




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
