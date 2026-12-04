#[path = "../🦀️.rs"]
mod usage;

use std::{env, io, path::Path};

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).expect("store root");
    let limit = env::args().nth(2).and_then(|arg| arg.parse::<usize>().ok());
    let mut checkpoints = 0;
    let result = usage::scan(Path::new(&path), |_| {
        checkpoints += 1;
        if Some(checkpoints) == limit {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
        }
        Ok(())
    })?;
    match result {
        Some(usage) => println!("{} {}", usage.entries, usage.bytes),
        None => println!("absent"),
    }
    Ok(())
}
