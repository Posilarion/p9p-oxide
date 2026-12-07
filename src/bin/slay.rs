use std::os::unix::process::CommandExt;
use std::process::Command;

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::iter::once("-9".to_string())
        .chain(std::env::args().skip(1))
        .collect();

    let env_plan9 = std::env::var("PLAN9").unwrap_or_default();

    let kill_path = PathBuf::from(format!("{env_plan9}/bin/kill"));

    let err = Command::new(&kill_path).args(&args).exec();

    eprintln!("failed to exec {}: {err}", kill_path.display());
    std::process::exit(1);
}
