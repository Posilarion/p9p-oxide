use std::process;

fn usage() {
    eprintln!("unicode {{ [-t] hex hex ... | hexmin-hexmax ... | [-n] char ... }}");
    process::exit(1);
}

fn main() {
    let mut oneline_flag = false;
    let mut encode_flag = false;
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        if args[0] == "-t" {
            oneline_flag = true;
            args.remove(0);
        } else if args[0] == "-n" {
            encode_flag = true;
            args.remove(0);
        } else if args[0].starts_with('-') {
            usage();
        }

        let emit = |text: String| {
            print!("{text} ");
            if !oneline_flag {
                println!();
            }
        };

        for arg in &args {
            let codepoint = if encode_flag {
                None
            } else {
                u32::from_str_radix(arg, 16).ok()
            };

            match codepoint {
                Some(num) => emit(char::from_u32(num).expect("unicode: bad range").to_string()),
                None => {
                    for c in arg.chars() {
                        emit(format!("{:X}", c as u32));
                    }
                }
            }
        }
    }
}
