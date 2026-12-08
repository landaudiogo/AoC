use std::collections::HashMap;
use std::fs;

fn main() {
    p1();
    p2();
}

fn p1() {
    let content = fs::read_to_string("./inputs/day8.txt").unwrap();
    let content = content.trim();
    let mut lines = content.lines();
    let line = lines.next().unwrap();
    let mut line = line.split(": ");
    let mut seed: Vec<char> = line.nth(1).unwrap().chars().collect();

    let line = lines.next().unwrap();
    let mut line = line.split(": ");
    let start: usize = line.nth(1).unwrap().parse().unwrap();

    let line = lines.next().unwrap();
    let mut line = line.split(": ");
    let length: usize = line.nth(1).unwrap().parse().unwrap();

    let mut i = 0;
    while seed.len() < start + length {
        let extension = Vec::from_iter(seed[i..(i + i + 1)].iter().rev().map(|e| *e));
        seed.extend(extension);
        i += 1;
    }
    println!(
        "p1: {}",
        String::from_iter(&seed[(start - 1)..(start - 1) + length])
    );
}

fn p2() {
    let content = fs::read_to_string("./inputs/day8.txt").unwrap();
    let content = content.trim();
    let mut lines = content.lines();
    let line = lines.next().unwrap();
    let mut line = line.split(": ");
    let mut seed: Vec<char> = line.nth(1).unwrap().chars().collect();

    let line = lines.next().unwrap();
    let mut line = line.split(": ");
    let mut start: usize = line.nth(1).unwrap().parse().unwrap();
    start += 100000000000000;

    let line = lines.next().unwrap();
    let mut line = line.split(": ");
    let length: usize = line.nth(1).unwrap().parse().unwrap();

    let mut i = 0;
    let mut seed_len = seed.len();
    let mut block_start = 0;
    let mut block_end = 0;
    loop {
        block_start = seed_len;
        block_end = seed_len + (i + 1);
        seed_len = block_end;

        if block_end > start + length {
            break;
        }

        i += 1;
    }

    let ref_start = i;
    let ref_end = i + i + 1;

    let mut i = 0;
    while seed.len() < ref_end {
        let extension = Vec::from_iter(seed[i..(i + i + 1)].iter().rev().map(|e| *e));
        seed.extend(extension);
        i += 1;
    }

    let block = Vec::from_iter(seed[ref_start..ref_end].iter().map(|c| *c).rev());
    let password =
        String::from_iter(&block[(start - 1 - block_start)..((start - 1 - block_start) + length)]);
    println!("p2: {}", password);
}
