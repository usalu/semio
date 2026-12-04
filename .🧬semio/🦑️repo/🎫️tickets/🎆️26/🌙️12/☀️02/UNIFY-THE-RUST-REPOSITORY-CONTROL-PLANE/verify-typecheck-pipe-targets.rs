#![crate_type="lib"]

use std::io::{self, Read};
use std::process::Stdio;

#[cfg(unix)]
use std::os::fd::AsRawFd as OwnedPipe;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle as OwnedPipe;

pub fn process_pipes() -> io::Result<(impl Read + OwnedPipe, Stdio, Stdio)> {
    let (reader, writer) = io::pipe()?;
    Ok((reader, Stdio::from(writer.try_clone()?), Stdio::from(writer)))
}
