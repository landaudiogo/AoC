use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    p1();
    p2();
}

fn p1() {
    let content = fs::read_to_string("./inputs/day3.txt").unwrap();
    let content = content.trim();
    let content: Vec<Vec<char>> = content
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let (MAX_WIDTH, MAX_HEIGHT) = (content.len(), content[0].len());
    let mut total = 0;
    for row in 0..MAX_HEIGHT {
        for col in 0..MAX_WIDTH {
            let max_square_width = MAX_WIDTH - col;
            let max_square_height = MAX_HEIGHT - row;
            let max_square_len = max_square_width.min(max_square_height);
            if max_square_len == 0 {
                continue;
            }
            for square_len in 1..max_square_len {
                if content[row][col] != '#' {
                    continue;
                }
                if content[row][col + square_len] != '#' {
                    continue;
                }
                if content[row + square_len][col] != '#' {
                    continue;
                }
                if content[row + square_len][col + square_len] != '#' {
                    continue;
                }
                total += 1;
            }
        }
    }
    println!("p1: {total}");
}

fn p2() {
    let content = fs::read_to_string("./inputs/day3.txt").unwrap();
    let content = content.trim();
    let content: Vec<Vec<char>> = content
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let (MAX_WIDTH, MAX_HEIGHT) = (content.len() as i32, content[0].len() as i32);
    let mut found: HashSet<Vec<(i32, i32)>> = HashSet::new();

    for (rowidx, row) in content.iter().enumerate() {
        for (colidx, cell) in row.iter().enumerate() {
            let (rowidx, colidx) = (rowidx as i32, colidx as i32);
            if *cell != '#' {
                continue;
            }
            for nrow in (rowidx as i32)..MAX_WIDTH {
                for ncol in (colidx as i32)..MAX_HEIGHT {
                    let mut candidate = vec![(rowidx, colidx)];
                    if nrow == rowidx && ncol == colidx {
                        continue;
                    }
                    let next = (nrow, ncol);
                    if content[next.0 as usize][next.1 as usize] != '#' {
                        continue;
                    }
                    candidate.push(next);
                    let v = (nrow - rowidx, ncol - colidx);
                    let v = (v.1, -v.0);
                    let next = (next.0 + v.0, next.1 + v.1);
                    if (next.0 >= MAX_WIDTH || next.0 < 0) || (next.1 >= MAX_HEIGHT || next.1 < 0) {
                        continue;
                    }
                    if content[next.0 as usize][next.1 as usize] != '#' {
                        continue;
                    }
                    candidate.push(next);
                    let v = (v.1, -v.0);
                    let next = (next.0 + v.0, next.1 + v.1);
                    if (next.0 >= MAX_WIDTH || next.0 < 0) || (next.1 >= MAX_HEIGHT || next.1 < 0) {
                        continue;
                    }
                    if content[next.0 as usize][next.1 as usize] != '#' {
                        continue;
                    }
                    candidate.push(next);
                    candidate.sort();
                    found.insert(candidate);
                }
            }
        }
    }
    println!("p2: {}", found.len());
}
