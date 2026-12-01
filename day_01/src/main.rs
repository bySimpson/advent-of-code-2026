use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use clap::Parser;
use anyhow::{Result};
use std::string::String;
use std::time::Instant;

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

    let mut ids = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        ids.push(u32::from_str(&line)?);
    }
    let parse_duration = parse_time.elapsed();
    let calc_time = Instant::now();
    let part12_time = Instant::now();
    let mut map = HashMap::<u32, u32>::new();

    ids.iter().for_each(|id| {
        *map.entry(*id).or_default() += 1;
    });

    let mut highest = Vec::<u32>::new();
    let mut lowest = Vec::<u32>::new();

    for _ in 0..3 {
        let c_highest = *map.iter().max_by_key( |&(_, count)| count).unwrap().0;
        highest.push(c_highest);
        map.remove(&c_highest);

        let c_lowest = *map.iter().min_by_key( |&(_, count)| count).unwrap().0;
        lowest.push(c_lowest);
        map.remove(&c_lowest);
    }

    let part1 = highest.iter().fold(1, |acc, x| acc * x);
    let part2 = lowest.iter().fold(1, |acc, x| acc * x);

    println!("Part 1: {:?}", part1);
    println!("Part 2: {:?}", part2);

    let part12_duration = part12_time.elapsed();
    let calc_duration = calc_time.elapsed();
    let total_duration = total_time.elapsed();

    println!("Part 1/2 ({:?}): {}", part12_duration, 0);
    println!("Perf - Total: {:?}, Parsing: {:?}, Calculation total: {:?}", total_duration, parse_duration, calc_duration);

    Ok(())
}