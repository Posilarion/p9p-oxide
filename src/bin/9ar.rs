use std::process::{self, Command};

// unlike slay as a no-return exec, this should be only as a wrapper.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let status = match Command::new("ar").args(&args).status() {
        Ok(s) => s,
        Err(err) => {
            eprintln!("{err}");
            process::exit(127);
        }
    };

    process::exit(status.code().unwrap_or(1));
}
