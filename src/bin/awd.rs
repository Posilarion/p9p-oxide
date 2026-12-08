use std::process::{self, Command};

fn usage() {
    eprintln!("usage: awd [label]");
    process::exit(1);
}

fn main() -> std::io::Result<()> {
    let sys: String;
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 1 {
        sys = String::from(" ");
        usage();
    } else if args.is_empty() {
        sys = String::from_utf8_lossy(&Command::new("hostname").output().unwrap().stdout)
            .trim()
            .to_string();
    } else {
        sys = args.into_iter().next().unwrap();
        if sys.starts_with('-') {
            usage();
        }
    }

    let pwd = std::env::current_dir()?;
    Command::new("label").arg(pwd.join(&sys));
    Ok(())
}
