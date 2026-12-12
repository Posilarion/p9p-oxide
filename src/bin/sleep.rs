// The original sleep from plan9port uses a naive approach to
// sleep using syscall, so here I also use a naive approach

use std::{thread, time};

fn main() {
    let secs: u64 = std::env::args()
        .nth(1)
        .unwrap_or_default()
        .parse::<u64>()
        .ok()
        .unwrap_or_default();

    let sleep_time = time::Duration::from_secs(secs);

    thread::sleep(sleep_time);
}
