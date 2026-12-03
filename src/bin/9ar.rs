use std::process::{self, Command};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let status = Command::new("ar")
        .args(&args)
        .status()
        .expect("9ar: cannot run command `ar`");

    if let Some(code) = status.code() {
        process::exit(code);
    } else {
        process::exit(1);
    }
}
