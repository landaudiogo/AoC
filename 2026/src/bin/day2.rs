use std::collections::HashMap;
use std::fs;

fn main() {
    p1();
    p2();
}

fn p1() {
    let content = fs::read_to_string("./inputs/day2.txt").unwrap();
    let content = content.trim();
    let pos = HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)]);
    let mut curr = 0;
    let mut total = 0;
    for nextc in content.chars() {
        let mut next = *pos.get(&nextc).unwrap();
        if next <= curr {
            next = next + 6;
        }
        total += next - curr;
        curr = next % 6;
    }
    println!("{total}");
}

fn p2() {
    let content = fs::read_to_string("./inputs/day2.txt").unwrap();
    let mut content: Vec<char> = content.trim().chars().collect();
    let pos = HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)]);
    content.sort_by(|a, b| {
        let a = *pos.get(&a).unwrap();
        let b = *pos.get(&b).unwrap();
        i32::cmp(&b, &a)
    });

    let mut curr = 0;
    let mut total = 0;
    for nextc in content {
        let mut next = *pos.get(&nextc).unwrap();
        if next <= curr {
            next = next + 6;
        }
        total += next - curr;
        curr = next % 6;
    }
    println!("{total:?}");
}
