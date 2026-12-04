use std::{env, fs::OpenOptions, io::{self, Write}, os::windows::fs::OpenOptionsExt, thread, time::Duration};

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).expect("holder path");
    let milliseconds = env::args().nth(2).expect("hold duration").parse().expect("milliseconds");
    let sharing = env::args().nth(3).map_or(1, |value| value.parse().expect("sharing mode"));
    let _holder = OpenOptions::new().read(true).share_mode(sharing).open(path)?;
    println!("held");
    io::stdout().flush()?;
    thread::sleep(Duration::from_millis(milliseconds));
    Ok(())
}
