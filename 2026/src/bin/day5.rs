use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    p1();
    p2();
}

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace((String, String)),
    Octal,
    Remove,
}

impl TryFrom<&str> for Button {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.len() == 1 {
            return Ok(Self::Append(value.parse().unwrap()));
        } else if value.starts_with("*") {
            return Ok(Self::Multiply(value.replace("*", "").parse().unwrap()));
        } else if value.starts_with("/") {
            return Ok(Self::Divide(value.replace("/", "").parse().unwrap()));
        } else if value.contains("->") {
            let digits: Vec<_> = value.split("->").map(|digit| digit).collect();
            return Ok(Self::Replace((digits[0].into(), digits[1].into())));
        } else if value == "bksp" {
            return Ok(Self::Remove);
        } else if value == "oct" {
            return Ok(Self::Octal);
        }
        return Err(());
    }
}

impl Button {
    fn apply(&self, state: u64) -> u64 {
        let res = match self {
            Self::Append(digit) => format!("{state}{digit}").parse().unwrap(),
            Self::Multiply(digit) => state * digit,
            Self::Divide(digit) => state / digit,
            Self::Replace((from, to)) => format!("{state}").replace(from, to).parse().unwrap(),
            Self::Octal => format!("{state:o}").parse().unwrap(),
            Self::Remove => {
                let mut res = format!("{state}");
                res.remove(res.len() - 1);
                if res == "" { 0 } else { res.parse().unwrap() }
            }
        };
        if format!("{res}").len() > 4 {
            state
        } else {
            res
        }
    }
}

fn p1() {
    let content = fs::read_to_string("./inputs/day5.txt").unwrap();
    let content = content.trim();
    let mut buttons = Vec::new();
    for elem in content.split_whitespace() {
        let button = Button::try_from(elem.replace("[", "").replace("]", "").as_str()).unwrap();
        buttons.push(button);
    }
    let mut numbers = HashSet::new();
    numbers.insert(0);

    let mut dfs = Vec::from([(0, 0)]);
    while let Some((npushed, state)) = dfs.pop() {
        if npushed == 3 {
            continue;
        }

        for button in buttons.iter() {
            let state = button.apply(state);
            dfs.push((npushed + 1, state));
            numbers.insert(state);
        }
    }

    println!("{}", numbers.iter().fold(0, |acc, number| { acc + number }));
}

fn p2() {
    let content = fs::read_to_string("./inputs/day5.txt").unwrap();
    let content = content.trim();
    let mut buttons = Vec::new();
    for elem in content.split_whitespace() {
        let button = Button::try_from(elem.replace("[", "").replace("]", "").as_str()).unwrap();
        buttons.push(button);
    }
    let mut numbers = HashSet::new();
    numbers.insert(0);

    let mut dfs = Vec::from([(0, 0)]);
    while let Some((npushed, state)) = dfs.pop() {
        for button in buttons.iter() {
            let state = button.apply(state);
            if numbers.get(&state).is_none() {
                dfs.push((npushed + 1, state));
            }
            numbers.insert(state);
        }
    }

    println!("{}", numbers.iter().fold(0, |acc, number| { acc + number }));
}
