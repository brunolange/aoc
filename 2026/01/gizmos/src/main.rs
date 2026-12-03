use std::collections::{BinaryHeap, HashMap};

mod io;

fn top_k<const K: usize>(counts: HashMap<usize, usize>) -> Vec<usize> {
    let mut heap = BinaryHeap::from_iter(counts.into_iter().map(|(k, v)| (v, k)));
    println!("heap = {:?}", heap);
    (0..K)
        .map(|_| {
            let (_, k) = heap.pop().unwrap();
            k
        })
        .collect()
}

fn main() {
    let counts = io::lines().map(|line| line.parse::<usize>().unwrap()).fold(
        HashMap::new(),
        |mut acc, curr| {
            *acc.entry(curr).or_insert(0) += 1 as usize;
            acc
        },
    );
    let top = top_k::<3>(counts);
    println!("top = {:?}", top);
    let product = top.iter().fold(1, |acc, curr| acc * curr);
    println!("product = {}", product);
}
