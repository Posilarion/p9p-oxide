use std::os::unix::process::CommandExt;
use std::process::{self, Command};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    args.insert(0, "-9");
    let _err = Command::new("$PLAN9/bin/kill")
        .args(&args)
        .status()
        .expect("cannot execute `$PLAN9/bin/kill`");

    // never back to this process...
}
