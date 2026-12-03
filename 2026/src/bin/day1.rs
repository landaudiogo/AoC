use std::collections::HashMap;
use std::fs;

fn main() {
    p1();
    p2();
}

fn p1() {
    let content = fs::read_to_string("./inputs/day1.txt").unwrap();
    let mut id_count: HashMap<u64, usize> = HashMap::new();

    for line in content.lines() {
        let line = line.parse::<u64>().unwrap();
        let count = id_count.entry(line).or_insert(0);
        *count += 1;
    }

    let mut entries = Vec::from_iter(id_count.into_iter());
    entries.sort_by(|a, b| usize::cmp(&b.1, &a.1));
    let (a, b, c) = (entries[0].0, entries[1].0, entries[2].0);
    println!("{} {} {} = {}", a, b, c, a * b * c);
}

fn p2() {
    let content = fs::read_to_string("./inputs/day1.txt").unwrap();
    let mut id_count: HashMap<u64, usize> = HashMap::new();

    for line in content.lines() {
        let line = line.parse::<u64>().unwrap();
        let count = id_count.entry(line).or_insert(0);
        *count += 1;
    }

    let mut entries = Vec::from_iter(id_count.into_iter());
    entries.sort_by(|a, b| usize::cmp(&b.1, &a.1));
    let nentries = entries.len();
    let (a, b, c) = (
        entries[nentries - 1].0,
        entries[nentries - 2].0,
        entries[nentries - 3].0,
    );
    println!("{} {} {} = {}", a, b, c, a * b * c);
}
