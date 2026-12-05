use crate::io::env;
use std::str::FromStr;
use std::{
    collections::{BinaryHeap, HashMap},
    i32,
};

mod io;

enum Part {
    One,
    Two,
}
impl FromStr for Part {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "One" | "1" => Ok(Part::One),
            "Two" | "2" => Ok(Part::Two),
            _ => Err(()),
        }
    }
}

fn top_k<const K: usize>(counts: HashMap<usize, i32>) -> Vec<usize> {
    let mut heap = BinaryHeap::from_iter(counts.into_iter().map(|(k, v)| (v, k)));
    (0..K)
        .map(|_| {
            let (_, k) = heap.pop().unwrap();
            k
        })
        .collect()
}

fn main() {
    let part: Part = env("PART").unwrap_or("One".to_string()).parse().unwrap();
    let counts = io::lines().map(|line| line.parse::<usize>().unwrap()).fold(
        HashMap::new(),
        |mut acc, curr| {
            let inc = match part {
                Part::One => 1,
                Part::Two => -1,
            };
            *acc.entry(curr).or_insert(0) += inc;
            acc
        },
    );
    let top = top_k::<3>(counts);
    let product = top.iter().product::<usize>();
    println!("{}", product);
}
