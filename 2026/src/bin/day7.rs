use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

fn main() {
    // p1();
    p2();
}

#[derive(Debug, Clone)]
enum Op {
    Between(String, String),
    Twice(String, String),
    Offset(String, (i64, i64)),
}

fn p1() {
    let content = fs::read_to_string("./inputs/day7.txt").unwrap();
    let content = content.trim();
    let mut pos_map: HashMap<String, (i64, i64)> = HashMap::new();
    let mut pending: HashMap<String, Op> = HashMap::new();
    let mut depended_on: HashMap<String, HashSet<String>> = HashMap::new();
    for line in content.lines() {
        if line.contains("is at") {
            let mut line = line.split_whitespace();
            let symbol = line.next().unwrap();
            let coordinate: Vec<i64> = line
                .nth(2)
                .unwrap()
                .split(",")
                .map(|c| c.parse().unwrap())
                .collect();
            pos_map.insert(symbol.into(), (coordinate[0], coordinate[1]));
        } else if line.contains("is between") {
            let line = line.replace("is between", "");
            let mut line = line.split_whitespace();
            let symbol = line.next().unwrap();
            let dep1 = line.next().unwrap();
            let dep2 = line.nth(1).unwrap();
            pending.insert(symbol.into(), Op::Between(dep1.into(), dep2.into()));
            depended_on
                .entry(dep1.into())
                .or_insert_with(|| HashSet::new())
                .insert(symbol.into());
            depended_on
                .entry(dep2.into())
                .or_insert_with(|| HashSet::new())
                .insert(symbol.into());
        } else {
            let line = line.replace("is", "").replace("from", "");
            let mut line = line.split_whitespace();
            let symbol = line.next().unwrap();
            let offset: Vec<i64> = line
                .next()
                .unwrap()
                .split(",")
                .map(|c| c.parse().unwrap())
                .collect();
            let dep = line.next().unwrap();
            pending.insert(
                symbol.into(),
                Op::Offset(dep.into(), (offset[0], offset[1])),
            );
            depended_on
                .entry(dep.into())
                .or_insert_with(|| HashSet::new())
                .insert(symbol.into());
        }
    }

    let mut visit: VecDeque<String> = VecDeque::new();
    pos_map.keys().for_each(|k| visit.push_back(k.clone()));
    while let Some(symbol) = visit.pop_front() {
        let pending_symbols: HashSet<String> = pending.keys().map(|k| k.to_string()).collect();

        let intersection = match depended_on.get(&symbol) {
            None => continue,
            Some(depends_on) => pending_symbols.intersection(depends_on),
        };

        for missing in intersection {
            match pending.get(missing).unwrap() {
                Op::Between(dep1, dep2) => match (pos_map.get(dep1), pos_map.get(dep2)) {
                    (None, None) | (None, Some(_)) | (Some(_), None) => {}
                    (Some(a), Some(b)) => {
                        let pos = (a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2);
                        // println!("bet {dep1} {a:?} {dep2} {b:?} => {missing}: {pos:?} ");
                        pos_map.insert(missing.into(), pos);
                        visit.push_back(missing.into());
                    }
                },
                Op::Offset(dep, offset) => match pos_map.get(dep) {
                    None => {}
                    Some(c) => {
                        let pos = (c.0 + offset.0, c.1 + offset.1);
                        pos_map.insert(missing.into(), pos);
                        visit.push_back(missing.into());
                    }
                },
                Op::Twice(_, _) => {}
            }
        }
    }

    println!("{:?}", pos_map.get("SHOVEL"));
}

fn p2() {
    let content = fs::read_to_string("./inputs/day7.txt").unwrap();
    let content = content.trim();
    let mut pos_map: HashMap<String, (i64, i64)> = HashMap::new();
    let mut pending: HashMap<String, Vec<Op>> = HashMap::new();
    let mut depended_on: HashMap<String, HashSet<String>> = HashMap::new();
    for line in content.lines() {
        if line.contains("is at") {
            let mut line = line.split_whitespace();
            let symbol = line.next().unwrap();
            let coordinate: Vec<i64> = line
                .nth(2)
                .unwrap()
                .split(",")
                .map(|c| c.parse().unwrap())
                .collect();
            pos_map.insert(symbol.into(), (coordinate[0], coordinate[1]));
        } else if line.contains("is between") {
            let line = line.replace("is between", "");
            let mut line = line.split_whitespace();
            let symbol = line.next().unwrap();
            let dep1 = line.next().unwrap();
            let dep2 = line.nth(1).unwrap();
            pending
                .entry(symbol.into())
                .or_insert_with(|| Vec::new())
                .push(Op::Between(dep1.into(), dep2.into()));
            depended_on
                .entry(dep1.into())
                .or_insert_with(|| HashSet::new())
                .insert(symbol.into());
            depended_on
                .entry(dep2.into())
                .or_insert_with(|| HashSet::new())
                .insert(symbol.into());
            pending
                .entry(dep1.into())
                .or_insert_with(|| Vec::new())
                .push(Op::Twice(symbol.into(), dep2.into()));
            depended_on
                .entry(symbol.into())
                .or_insert_with(|| HashSet::new())
                .insert(dep1.into());
            depended_on
                .entry(dep2.into())
                .or_insert_with(|| HashSet::new())
                .insert(dep1.into());
            pending
                .entry(dep2.into())
                .or_insert_with(|| Vec::new())
                .push(Op::Twice(symbol.into(), dep1.into()));
            depended_on
                .entry(symbol.into())
                .or_insert_with(|| HashSet::new())
                .insert(dep2.into());
            depended_on
                .entry(dep1.into())
                .or_insert_with(|| HashSet::new())
                .insert(dep2.into());
        } else {
            let line = line.replace("is", "").replace("from", "");
            let mut line = line.split_whitespace();
            let symbol = line.next().unwrap();
            let offset: Vec<i64> = line
                .next()
                .unwrap()
                .split(",")
                .map(|c| c.parse().unwrap())
                .collect();
            let dep = line.next().unwrap();
            pending
                .entry(symbol.into())
                .or_insert_with(|| Vec::new())
                .push(Op::Offset(dep.into(), (offset[0], offset[1])));
            depended_on
                .entry(dep.into())
                .or_insert_with(|| HashSet::new())
                .insert(symbol.into());
            pending
                .entry(dep.into())
                .or_insert_with(|| Vec::new())
                .push(Op::Offset(symbol.into(), (-offset[0], -offset[1])));
            depended_on
                .entry(symbol.into())
                .or_insert_with(|| HashSet::new())
                .insert(dep.into());
        }
    }

    let mut visit: VecDeque<String> = VecDeque::new();
    pos_map.keys().for_each(|k| {
        visit.push_back(k.clone());
        pending.remove(k);
    });
    while let Some(symbol) = visit.pop_front() {
        let pending_symbols: HashSet<String> = pending.keys().map(|k| k.to_string()).collect();

        let intersection = match depended_on.get(&symbol) {
            None => {
                continue;
            }
            Some(depends_on) => pending_symbols.intersection(depends_on),
        };

        for missing in intersection {
            let ops = pending.get(missing).unwrap();
            for op in ops.clone() {
                match op {
                    Op::Between(dep1, dep2) => match (pos_map.get(&dep1), pos_map.get(&dep2)) {
                        (None, None) | (None, Some(_)) | (Some(_), None) => {}
                        (Some(a), Some(b)) => {
                            let pos = (a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2);
                            pos_map.insert(missing.into(), pos);
                            pending.remove(missing);
                            visit.push_back(missing.into());
                        }
                    },
                    Op::Twice(dep1, dep2) => match (pos_map.get(&dep1), pos_map.get(&dep2)) {
                        (None, None) | (None, Some(_)) | (Some(_), None) => {}
                        (Some(a), Some(b)) => {
                            let pos = (a.0 + (b.0 - a.0) * 2, a.1 + (b.1 - a.1) * 2);
                            pos_map.insert(missing.into(), pos);
                            pending.remove(missing);
                            visit.push_back(missing.into());
                        }
                    },
                    Op::Offset(dep, offset) => match pos_map.get(&dep) {
                        None => {}
                        Some(c) => {
                            let pos = (c.0 + offset.0, c.1 + offset.1);
                            pos_map.insert(missing.into(), pos);
                            pending.remove(missing);
                            visit.push_back(missing.into());
                        }
                    },
                }
            }
        }
    }

    // println!("{pos_map:?}");
    println!("{}", pos_map.len());
    println!("{:?}", pending);
    // let position_keys: HashSet<String> = pos_map.keys().map(|e| e.clone()).collect();
    // let depended_keys: HashSet<String> = depended_on.keys().map(|e| e.clone()).collect();
    // for key in position_keys.intersection(&depended_keys) {
    //     let depends_on = depended_on.get(key).unwrap();
    //     for key in depends_on {
    //         let Some(ops) = pending.get(key) else {
    //             continue;
    //         };
    //         let ops = ops.clone();
    //         println!("==={key}===");
    //         for op in ops {
    //             match op {
    //                 Op::Between(dep1, dep2) => match (pos_map.get(&dep1), pos_map.get(&dep2)) {
    //                     (None, None) => {}
    //                     (Some(a), None) => {
    //                         println!("[B] {dep1} {a:?} {dep2} (?, ?)");
    //                     }
    //                     (None, Some(b)) => {
    //                         println!("[B] {dep1} (?, ?) {dep2} {b:?}");
    //                     }
    //                     (Some(a), Some(b)) => {
    //                         println!("impossible: {dep1} {dep2}");
    //                     }
    //                 },
    //                 Op::Twice(dep1, dep2) => match (pos_map.get(&dep1), pos_map.get(&dep2)) {
    //                     (None, None) => {}
    //                     (Some(a), None) => {
    //                         println!("[T] {dep1} {a:?} {dep2} (?, ?)");
    //                     }
    //                     (None, Some(b)) => {
    //                         println!("[T] {dep1} (?, ?) {dep2}: {b:?}");
    //                     }
    //                     (Some(a), Some(b)) => {
    //                         println!("impossible: {dep1} {dep2}");
    //                     }
    //                 },
    //                 Op::Offset(dep, offset) => match pos_map.get(&dep) {
    //                     None => {}
    //                     Some(c) => {
    //                         println!("impossible: {dep}");
    //                     }
    //                 },
    //             }
    //         }
    //         println!("\n\n");
    //     }
    // }
}
