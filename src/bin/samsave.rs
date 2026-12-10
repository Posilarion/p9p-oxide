use std::fs::File;
use std::io::{self, Write};

fn save(filename: &str) -> io::Result<()> {
    let mut stdin = io::stdin().lock();
    let mut file = File::create(filename)?;
    io::copy(&mut stdin, &mut file)?;
    file.flush()?;
    Ok(())
}

fn main() -> io::Result<()> {
    let filename: String = std::env::args().nth(1).unwrap_or_default();
    let edit_mode: String = std::env::args().nth(2).unwrap_or_default();
    if edit_mode == "-f" {
        println!("{filename}");
        save(&filename)?;
    } else {
        println!("{filename}?");
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;
        if buffer.starts_with('Y') || buffer.starts_with('y') {
            save(&filename)?;
        }
    }
    Ok(())
}
