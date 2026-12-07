use std::fs::OpenOptions;
use std::io::{self, Write};

fn label(args: &str) -> io::Result<()> {
    let mut tty = OpenOptions::new().write(true).open("/dev/tty")?;
    write!(tty, "\x1b];{args}\x07")?;
    tty.flush()?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let _ = label(&(args.join(" ")));
}
