use std::fs::OpenOptions;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let filename: String = std::env::args().nth(1).unwrap_or_default();

    let mut file = OpenOptions::new().read(true).open(filename)?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    print!("{contents}");
    Ok(())
}
