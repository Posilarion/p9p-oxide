use std::path::PathBuf;
use normalize_path::NormalizePath;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args[0] == "-d" {
        args.remove(0);
        let path: PathBuf = args.iter().collect();
        println!("{}", path.normalize().display());
    } else {
        for arg in args {
            println!("{}", PathBuf::from(arg).normalize().display());
        }
    }
}
