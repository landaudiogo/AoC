use std::collections::{HashSet, VecDeque};
use std::fs;

fn main() {
    p1();
    p2();
}

fn repeat(state: &Vec<char>, len: usize) -> Vec<char> {
    let mut res = Vec::new();
    for idx in 0..len {
        res.push(state[idx % state.len()]);
    }
    return res;
}

fn valid(state: &Vec<char>, target: &Vec<char>) -> bool {
    for idx in 0..state.len() {
        if state[idx] != target[idx] && target[idx] != '?' {
            return false;
        }
    }
    return true;
}

fn p1() {
    let content = fs::read_to_string("./inputs/day4.txt").unwrap();
    let content = content.trim();
    let mut total = 0;
    for target in content.lines() {
        let target: Vec<char> = target.chars().collect();
        let mut bfs = VecDeque::new();
        for move_ in ['r', 'o', 'y', 'g', 'b', 'v'] {
            bfs.push_back(vec![move_]);
        }
        while let Some(state) = bfs.pop_front() {
            if !valid(&state, &target) {
                continue;
            }
            // try to end
            let instruction = repeat(&state, target.len());
            // println!("i: {:?}", instruction);
            if valid(&instruction, &target) {
                total += state.len();
                break;
            }
            for move_ in ['r', 'o', 'y', 'g', 'b', 'v'] {
                let mut state = state.clone();
                state.push(move_);
                bfs.push_back(state);
            }
        }
    }
    println!("{total}");
}

fn p2() {
    let content = fs::read_to_string("./inputs/day4.txt").unwrap();
    let target = content.replace("\n", "");
    let target: Vec<char> = target.chars().collect();

    for size in 1..=target.len() {
        let mut state: Vec<char> = (0..size).map(|_| '?').collect();
        let mut success = true;
        for idx in 0..target.len() {
            if (target[idx] != '?')
                && (state[idx % size] != '?')
                && (state[idx % size] != target[idx])
            {
                success = false;
                break;
            }
            if target[idx] != '?' {
                state[idx % size] = target[idx];
            }
        }
        if success {
            println!("success: {}", state.len());
            break;
        }
    }
    // println!("{total}");
}
