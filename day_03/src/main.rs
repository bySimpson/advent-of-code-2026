pub mod tile;

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use clap::Parser;
use anyhow::{Result};
use std::string::String;
use std::time::Instant;
use crate::tile::Tile;
use rayon::prelude::*;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    path: String,
    #[arg(short, long)]
    debug: bool
}


fn main() -> Result<()> {
    let total_time = Instant::now();
    
    
    let args = Args::parse();
    let parse_time = Instant::now();
    let file = File::open(args.path)?;
    let reader = BufReader::new(file);

    let mut forrest: Vec<Vec<Tile>> = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        let mut c_row: Vec<Tile> = Vec::new();
        for c_char in line.chars() {
            c_row.push(Tile::from_char(&c_char))
        }
        forrest.push(c_row);
    }

    let parse_duration = parse_time.elapsed();
    let calc_time = Instant::now();
    let part1_time = Instant::now();

    let mut part_01 = 0;

    let x_size = forrest[0].len();
    let y_size = forrest.len();

    forrest.iter().enumerate().for_each(|(x, row)| {
        row.iter().enumerate().for_each(|(y, tile)| {
            if tile == &Tile::Tree {
                let radius = usize::min(x_size - x, y_size - y);
                for c_dist in 1..radius {
                    if forrest[x+c_dist][y] == Tile::Tree && forrest[x][y+c_dist] == Tile::Tree && forrest[x+c_dist][y+c_dist] == Tile::Tree {
                        part_01 += 1;
                    }
                }
            }
        })
    });

    let part1_duration = part1_time.elapsed();

    let part2_time = Instant::now();
    let mut part_02 = 0;

    forrest.iter().enumerate().for_each(|(x_left_upper, row)| {
        row.iter().enumerate().for_each(|(y_left_upper, _)| {
            let radius = usize::min(x_size - x_left_upper, y_size - y_left_upper);
            for c_dist in 0..radius {
                // in the x row a tree has been found
                if forrest[x_left_upper+c_dist][y_left_upper] == Tile::Tree { // x1
                    let inner_radius = usize::min(x_size - x_left_upper - c_dist, y_size - y_left_upper - c_dist);
                    for c_inner_dist in 1..inner_radius {
                        if forrest[x_left_upper+c_dist+c_inner_dist][y_left_upper+c_dist] == Tile::Tree  && // x2
                            forrest[x_left_upper+c_inner_dist][y_left_upper+c_dist+c_inner_dist] == Tile::Tree && // x3
                            forrest[x_left_upper][y_left_upper+c_inner_dist] == Tile::Tree { //x4
                            part_02 += 1;
                        }
                    }
                }
            }
        })
    });

    let part2_duration = part2_time.elapsed();
    let calc_duration = calc_time.elapsed();
    let total_duration = total_time.elapsed();

    println!("Part 1 ({:?}): {}", part1_duration, part_01);
    println!("Part 2 ({:?}): {}", part2_duration, part_02);
    println!("Perf - Total: {:?}, Parsing: {:?}, Calculation total: {:?}", total_duration, parse_duration, calc_duration);

    Ok(())
}