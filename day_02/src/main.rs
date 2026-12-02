pub mod waypoint;

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use clap::Parser;
use anyhow::{Result};
use std::string::String;
use std::time::Instant;
use waypoint::Waypoint;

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

    let mut waypoint_map = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        for c_char in line.chars() {
            waypoint_map.push(Waypoint::from_char(c_char))
        }
    }
    let parse_duration = parse_time.elapsed();
    let calc_time = Instant::now();
    let part1_time = Instant::now();

    let (part_01, _) = waypoint_map.iter().fold((0, Waypoint::Red), |(dist, c_pos), &dest| {
        let travelled = c_pos.travel_to(&dest);
        (dist + travelled, dest)
    });

    let part1_duration = part1_time.elapsed();

    let part2_time = Instant::now();

    let mut c_pos = Waypoint::Red;
    let mut part_02 = 0;
    'outer: for _ in 0..=waypoint_map.len() {
        'inner: for i in (1..=6).rev() {
            let c_farthest_away = c_pos.get_waypoint_at_distance(i);
            let pos = waypoint_map.iter().position(|&x| x == c_farthest_away);
            if let Some(pos) = pos {
                part_02 += i;
                c_pos = c_farthest_away;
                waypoint_map.remove(pos);
                break 'inner;
            }
        }
    }

    let part2_duration = part2_time.elapsed();
    let calc_duration = calc_time.elapsed();
    let total_duration = total_time.elapsed();

    println!("Part 1 ({:?}): {}", part1_duration, part_01);
    println!("Part 2 ({:?}): {}", part2_duration, part_02);
    println!("Perf - Total: {:?}, Parsing: {:?}, Calculation total: {:?}", total_duration, parse_duration, calc_duration);

    Ok(())
}