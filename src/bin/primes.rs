use primes::{PrimeSet, Sieve};
use std::process;

fn usage() {
    eprintln!("usage: primes starting [ending]");
    process::exit(1);
}

fn main() {
    let mut pset = Sieve::new();
    let start: String = std::env::args().nth(1).unwrap_or_default();
    let end: String = std::env::args().nth(2).unwrap_or_default();

    if end.is_empty() {
        if start.is_empty() {
            usage();
        } else {
            let (_ix, n) = pset.find(start.parse::<u64>().ok().unwrap_or_default());
            println!("{n}");
        }
    } else {
        let start_v: u64 = start.parse::<u64>().ok().unwrap_or_default();
        let end_v: u64 = end.parse::<u64>().ok().unwrap_or_default();
        for n_iter in pset
            .iter()
            .skip_while(|&p| p < start_v)
            .take_while(|&p| p <= end_v)
        {
            println!("{n_iter}");
        }
    }
}
