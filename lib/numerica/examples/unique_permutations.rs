//! Unique permutations of short lists of numbers and strings.
//!
//! Run the same source with baseline and candidate Numerica revisions.
use std::{hint::black_box, time::Instant};

use numerica::combinatorics::unique_permutations;

fn main() {
    let budget: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "100000".into())
        .parse()
        .unwrap();
    println!("length,entries,permutations,rounds,elapsed_ns");
    for n in 1..=8usize {
        let distinct: Vec<usize> = (0..n).map(|i| (7 * i + 3) % n).collect();
        let pairs: Vec<usize> = distinct.iter().map(|i| i / 2).collect();
        let strings: Vec<String> = distinct.iter().map(|i| format!("index_{i}")).collect();

        fn measure<T: Clone + Ord + std::hash::Hash>(name: &str, list: &[T], budget: usize) {
            let count = unique_permutations(list).1.len();
            let rounds = (budget / count).max(1);
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(unique_permutations(black_box(list)));
            }
            println!(
                "{},{name},{count},{rounds},{}",
                list.len(),
                start.elapsed().as_nanos()
            );
        }
        measure("distinct", &distinct, budget);
        measure("pairs", &pairs, budget);
        measure("strings", &strings, budget);
    }
}
