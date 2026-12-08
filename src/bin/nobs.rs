fn main() {
    let args: String = std::env::args().skip(1).collect();
    let mut out = String::with_capacity(args.len());
    for ch in args.chars() {
        if ch == '\x08' {
            out.pop();
        } else {
            out.push(ch);
        }
    }

    println!("{out}");
}
