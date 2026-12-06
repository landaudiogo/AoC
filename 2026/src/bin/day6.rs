use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;

fn main() {
    p1();
    p2();
}

fn p1() {
    let content = fs::read_to_string("./inputs/day6.txt").unwrap();
    let content = content.trim();

    let mut edge_map: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut node_edges: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in content.lines() {
        let mut edges = line.split("-");
        let src: usize = edges.next().unwrap().parse().unwrap();
        let targets = edges
            .next()
            .unwrap()
            .split(",")
            .map(|t| t.parse::<usize>().unwrap());
        for target in targets {
            edge_map.insert((src, target));
            edge_map.insert((target, src));

            node_edges
                .entry(src)
                .or_insert_with(|| HashSet::new())
                .insert(target);
            node_edges
                .entry(target)
                .or_insert_with(|| HashSet::new())
                .insert(src);
        }
    }

    let square_len = (node_edges.len() as i32).isqrt();
    let mut grid: Vec<Vec<usize>> = Vec::new();
    for _ in 0..square_len {
        let mut row = Vec::new();
        for _ in 0..(node_edges.len() as u32).isqrt() {
            row.push(0)
        }
        grid.push(row);
    }

    let mut corner = None;
    for (node, edges) in node_edges.iter() {
        if edges.len() == 2 {
            corner = Some(*node);
            break;
        }
    }

    let mut included = HashSet::new();
    let corner = corner.unwrap();
    grid[0][0] = corner;
    let mut corner_edges = node_edges.remove(&corner).unwrap().into_iter();
    grid[0][1] = corner_edges.next().unwrap();
    grid[1][0] = corner_edges.next().unwrap();
    included.insert(grid[0][0]);
    included.insert(grid[0][1]);
    included.insert(grid[1][0]);

    let mut visit: VecDeque<(i32, i32)> = VecDeque::new();
    visit.extend([(1, 1), (0, 2), (2, 0)]);
    while let Some((x, y)) = visit.pop_front() {
        let mut candidates: Option<HashSet<usize>> = None;
        for (nx, ny) in [(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)] {
            if (nx < 0) || (nx >= square_len) || (ny < 0) || (ny >= square_len) {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            let neighbour_edges = node_edges.get(&grid[nx][ny]).map(|s| s.clone());

            candidates = match (candidates, neighbour_edges) {
                (None, None) => None,
                (Some(set), None) | (None, Some(set)) => Some(set),
                (Some(candidates), Some(set)) => Some(HashSet::from_iter(
                    set.intersection(&candidates).into_iter().map(|e| *e),
                )),
            };
        }

        let candidates = candidates.unwrap();
        let mut candidates: Vec<usize> = candidates.difference(&included).map(|e| *e).collect();
        if candidates.len() > 1 {
            visit.push_back((x, y));
            continue;
        } else if candidates.len() == 0 {
            continue;
        }

        let candidate = candidates.pop().unwrap();

        grid[x as usize][y as usize] = candidate;
        included.insert(candidate);
        for (nx, ny) in [(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)] {
            if (nx < 0) || (nx >= square_len) || (ny < 0) || (ny >= square_len) {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if grid[nx][ny] == 0 {
                visit.push_back((nx as i32, ny as i32));
            }
        }
    }

    println!(
        "p1: {:?}",
        grid[(square_len / 2) as usize][(square_len / 2) as usize]
    );
}

fn p2() {
    let content = fs::read_to_string("./inputs/day6.txt").unwrap();
    let content = content.trim();

    // BTreeSet<(edgecount, edges)>
    // let nodes: BTreeSet<(usize, u32, HashSet<usize>)> = BTreeSet::new();
    let mut edge_map: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut node_edges: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in content.lines() {
        let mut edges = line.split("-");
        let src: usize = edges.next().unwrap().parse().unwrap();
        let targets = edges
            .next()
            .unwrap()
            .split(",")
            .map(|t| t.parse::<usize>().unwrap());
        for target in targets {
            edge_map.insert((src, target));
            edge_map.insert((target, src));

            node_edges
                .entry(src)
                .or_insert_with(|| HashSet::new())
                .insert(target);
            node_edges
                .entry(target)
                .or_insert_with(|| HashSet::new())
                .insert(src);
        }
    }

    let square_len = (node_edges.len() as i32).isqrt();
    let mut grid: Vec<Vec<usize>> = Vec::new();
    for _ in 0..square_len {
        let mut row = Vec::new();
        for _ in 0..(node_edges.len() as u32).isqrt() {
            row.push(0)
        }
        grid.push(row);
    }

    let mut corner = None;
    for (node, edges) in node_edges.iter() {
        if edges.len() == 2 {
            corner = Some(*node);
            break;
        }
    }

    let mut included = HashSet::new();
    let corner = corner.unwrap();
    grid[0][0] = corner;
    let mut corner_edges = node_edges.remove(&corner).unwrap().into_iter();
    grid[0][1] = corner_edges.next().unwrap();
    grid[1][0] = corner_edges.next().unwrap();
    included.insert(grid[0][0]);
    included.insert(grid[0][1]);
    included.insert(grid[1][0]);

    let mut visit: VecDeque<(i32, i32)> = VecDeque::new();
    visit.extend([(1, 1), (0, 2), (2, 0)]);
    while let Some((x, y)) = visit.pop_front() {
        let mut candidates: Option<HashSet<usize>> = None;
        for (nx, ny) in [(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)] {
            if (nx < 0) || (nx >= square_len) || (ny < 0) || (ny >= square_len) {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            let neighbour_edges = node_edges.get(&grid[nx][ny]).map(|s| s.clone());

            candidates = match (candidates, neighbour_edges) {
                (None, None) => None,
                (Some(set), None) | (None, Some(set)) => Some(set),
                (Some(candidates), Some(set)) => Some(HashSet::from_iter(
                    set.intersection(&candidates).into_iter().map(|e| *e),
                )),
            };
        }

        let candidates = candidates.unwrap();
        let mut candidates: Vec<usize> = candidates.difference(&included).map(|e| *e).collect();
        if candidates.len() > 1 {
            visit.push_back((x, y));
            continue;
        } else if candidates.len() == 0 {
            continue;
        }

        let candidate = candidates.pop().unwrap();

        grid[x as usize][y as usize] = candidate;
        included.insert(candidate);
        for (nx, ny) in [(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)] {
            if (nx < 0) || (nx >= square_len) || (ny < 0) || (ny >= square_len) {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if grid[nx][ny] == 0 {
                visit.push_back((nx as i32, ny as i32));
            }
        }
    }

    let mut coordinates: BTreeMap<usize, (i32, i32)> = BTreeMap::new();

    for row in 0..square_len {
        for col in 0..square_len {
            match grid[row as usize][col as usize] {
                1 | 2 | 3 | 2026 => {
                    coordinates.insert(grid[row as usize][col as usize], (row, col));
                }

                _ => {}
            }
        }
    }
    let (id1, id2, id3) = ((47, 30), (29, 59), (56, 35));
    println!("{:?}", (id2.0 - id1.0, id2.1 - id1.1));
    println!("{:?}", (id3.0 - id1.0, id3.1 - id1.1));
    println!("{:?}", (id3.0 - id2.0, id3.1 - id2.1));

    println!("{:?}", coordinates);
    let (id1, id2, id3) = (
        coordinates.get(&1).unwrap(),
        coordinates.get(&2).unwrap(),
        coordinates.get(&3).unwrap(),
    );
    println!("{:?}", (id2.0 - id1.0, id2.1 - id1.1));
    println!("{:?}", (id3.0 - id1.0, id3.1 - id1.1));
    println!("{:?}", (id3.0 - id2.0, id3.1 - id2.1));
}
