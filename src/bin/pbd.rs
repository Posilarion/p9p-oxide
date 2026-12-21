fn main() {
    let pwd = std::env::current_dir().expect("failed to get current dir");
    println!("{}", pwd.file_name().and_then(|s| s.to_str()).unwrap_or(""));
}
