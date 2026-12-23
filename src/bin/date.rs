use std::{
    env, process,
    time::{SystemTime, UNIX_EPOCH},
};

fn usage() -> ! {
    eprintln!("usage: date [-un] [seconds]");
    process::exit(1);
}

fn main() {
    let mut utc = false;
    let mut numeric = false;
    let mut seconds: Option<i64> = None;

    for arg in env::args().skip(1) {
        if arg.starts_with('-') && arg.len() > 1 {
            for flag in arg.chars().skip(1) {
                match flag {
                    'u' => utc = true,
                    'n' => numeric = true,
                    _ => usage(),
                }
            }
        } else if seconds.is_none() {
            seconds = Some(arg.parse::<i64>().unwrap_or_else(|_| usage()));
        } else {
            usage();
        }
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .cast_signed();
    let timestamp = seconds.unwrap_or(now);

    if numeric {
        println!("{timestamp}");
        return;
    }

    let time = libc::time_t::try_from(timestamp).unwrap_or_else(|_| usage());
    // SAFETY: `tm` is zero-initialized and passed to a libc function that
    // initializes it before use.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `time` and `tm` are valid pointers for the duration of the call.
    let result = unsafe {
        if utc {
            libc::gmtime_r(&raw const time, &raw mut tm)
        } else {
            libc::localtime_r(&raw const time, &raw mut tm)
        }
    };
    if result.is_null() {
        usage();
    }

    let format = b"%a %b %e %H:%M:%S %Z %Y\0";
    let mut buf = [0u8; 64];
    // SAFETY: `buf` and `format` are valid NUL-terminated buffers, and `tm` was
    // initialized by `gmtime_r`/`localtime_r` above.
    let len = unsafe {
        libc::strftime(
            buf.as_mut_ptr().cast(),
            buf.len(),
            format.as_ptr().cast(),
            &raw const tm,
        )
    };

    println!("{}", String::from_utf8_lossy(&buf[..len]));
}
