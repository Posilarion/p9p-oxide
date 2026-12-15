use primes::factors;

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .unwrap_or_default()
        .parse::<u64>()
        .ok()
        .unwrap_or_default();

    let factors: Vec<u64> = factors(n);

    println!("{n}");
    for factor in factors {
        println!("     {factor}");
    }
}
