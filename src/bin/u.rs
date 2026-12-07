use std::os::unix::process::CommandExt;
use std::process::{self, Command};

fn main() {
    if let Ok(env_plan9) = std::env::var("PLAN9") {
        let plan9_bin = format!("{env_plan9}/bin");
        let env_path = std::env::var("PATH").unwrap_or_default();
        let env_path_new = format!(
            "{}:{plan9_bin}",
            env_path
                .split(':')
                .filter(|entry| *entry != plan9_bin)
                .collect::<Vec<_>>()
                .join(":")
        );
        unsafe {
            std::env::set_var("PATH", env_path_new);
        }
    }

    // run command
    let command: Vec<String> = std::env::args().skip(1).collect();

    if let Some((program, args)) = command.split_first() {
        let err = Command::new(program).args(args).exec();
        eprintln!("failed to run {program} {err}");
        process::exit(1);
    }
}
