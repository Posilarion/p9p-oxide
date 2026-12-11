fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut nflag: bool = false;
    if !args.is_empty() {
        if args[0] == "-n" {
            nflag = true;
            args.remove(0);
        }
        for arg in &args {
            print!("{arg} ");
        }
        if !nflag {
            println!();
        }
    }
}
