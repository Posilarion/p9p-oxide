fn main() {
    match std::env::var("PLAN9") {
        Ok(_val) => (),
        Err(_) => unsafe {
            std::env::set_var("PLAN9", "/usr/local/plan9");
        },
    }
    // TODO: PATH environment variable
    // TODO: execute command as `9 <command>`
}
