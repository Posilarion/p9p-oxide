use std::process::Command;

fn main() {
    println!("# To unbundle, run this file");

    let files: Vec<String> = std::env::args().skip(1).collect();
    for file in files {
        println!("echo {file}");
        println!("sed 's/.//' >{file} <<'//GO.SYSIN DD {file}'");

        let _status = Command::new("sed")
            .args(["s/^/-/", &file])
            .status()
            .expect("failed to execute command `sed`");

        println!("//GO.SYSIN DD {file}");
    }
    // change this into a lambda expression?
}
