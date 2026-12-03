use std::process::{self, Command};

fn main() {
    // set environment variable `PLAN9`
    match std::env::var("PLAN9") {
        Ok(_val) => (),
        Err(_) => unsafe {
            std::env::set_var("PLAN9", "/usr/local/plan9");
        },
    }

    // set environment variable `PATH`
    let env_plan9 = std::env::var("PLAN9").unwrap();
    let env_plan9_bin = format!("{env_plan9}/bin");
    let prefix = format!("{env_plan9_bin}:");

    let current_path = std::env::var("PATH").unwrap_or_default();

    if !current_path.starts_with(&prefix) {
        let new_path = if current_path.is_empty() {
            env_plan9_bin
        } else {
            format!("{prefix}{current_path}")
        };

        unsafe {
            std::env::set_var("PATH", new_path);
        }
    }

    // run command
    let command: Vec<String> = std::env::args().skip(1).collect();

    if let Some((program, args)) = command.split_first() {
        match Command::new(program).args(args).status() {
            Ok(status) => {
                process::exit(status.code().unwrap_or(1));
            }
            Err(err) => {
                eprintln!("failed to run {program} {err}");
                process::exit(1);
            }
        }
    }
}
