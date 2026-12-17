extern crate self as machine_state;

#[path = SERVE_COMMAND_PATH]
mod serve;

use serde_json::Value;
use std::io;
use std::path::{Path, PathBuf};

pub fn path(root: &Path, _: Vec<&str>, _: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    root.to_path_buf()
}

mod session_store {
    pub fn now() -> u64 { 1000 }
    pub fn alive(pid: u64) -> bool { pid == 42 }
}

mod version {
    use super::*;
    pub fn observe_cancellation() -> Option<fn() -> bool> { None }
    pub fn start_directory(_: &dyn Fn(&str) -> Option<String>) -> io::Result<PathBuf> {
        Ok(PathBuf::from(std::env::var_os("SERVE_PROBE_ROOT").unwrap()))
    }
    pub fn paired_root(root: &Path) -> io::Result<Option<&Path>> { Ok(Some(root)) }
    pub fn system_languages() {}
    pub fn language<T>(_: &Value, _: &[Value], _: &[String], _: &dyn Fn(&str) -> Option<String>, _: T) -> io::Result<&'static str> { Ok("en") }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(serve::try_run(&args).unwrap());
}
