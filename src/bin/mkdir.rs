use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::process;

fn usage() -> ! {
    eprintln!("usage: mkdir [-p] [-m mode] dir...");
    process::exit(1);
}

fn main() {
    let mut builder = DirBuilder::new();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        if args.contains(&String::from("-p")) {
            builder.recursive(true);
            args.retain(|x| x != "-p");
        }

        let mode: u32;
        if let Some(idx) = args.iter().position(|x| x == "-m") {
            mode = match args
                .get(idx + 1)
                .and_then(|m| u32::from_str_radix(m, 8).ok())
            {
                Some(mode) if mode <= 0o777 => mode,
                _ => usage(),
            };
            args.drain(idx..=idx + 1);
            builder.mode(mode);
        }

        for path in args {
            let _ = builder.create(path);
        }
    }
}
