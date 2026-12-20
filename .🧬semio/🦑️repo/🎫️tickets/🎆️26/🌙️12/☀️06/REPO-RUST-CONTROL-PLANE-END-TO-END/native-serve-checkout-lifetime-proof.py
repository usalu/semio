from pathlib import Path
import subprocess
import sys
import tempfile

live, cut, ticket, rustc = map(Path, sys.argv[1:])
def selection(path):
    source = path.read_text()
    end = source.index("    let directory = POLICY", source.index("pub fn try_run(args:"))
    prefix = source[:end]
    begin = max(prefix.rfind("    let start = version::start_directory"), prefix.rfind("    let root = version::start_directory"))
    if begin < 0:
        raise ValueError(f"Native serve checkout selection missing in {path}")
    return prefix[begin:end]

def driver(selection):
    return """
use std::io;
use std::path::{Path,PathBuf};
mod version {
    use super::*;
    pub fn start_directory(env: &dyn Fn(&str) -> Option<String>) -> io::Result<PathBuf> {
        env("workspace").map(PathBuf::from).ok_or(io::ErrorKind::NotFound.into())
    }
    pub fn paired_root(start: &Path) -> Result<Option<&Path>,String> {
        Ok(start.ancestors().find(|ancestor| ancestor.file_name().and_then(|v| v.to_str())==Some("repo")))
    }
}
fn diagnostic(_: &str) -> io::Result<()> { Ok(()) }
fn message(_: &str,key:&str,_:&[()])->String { key.into() }
fn execute(env: impl Fn(&str)->Option<String>, report: &mut Option<PathBuf>) -> Option<i32> {
    let language="en";
    let usage=2;
""" + selection + """
    *report=Some(root.join("serve-state"));
    Some(0)
}
fn main() {
    let checkout=PathBuf::from("repo").join("deep").join("nested");
    let mut report=None;
    assert_eq!(execute(|_|Some(checkout.to_string_lossy().into_owned()),&mut report),Some(0));
    assert_eq!(report,Some(PathBuf::from("repo").join("serve-state")));
    for selected in [None,Some("absent".to_owned())] {
        let mut report=None;
        assert_eq!(execute(|_|selected.clone(),&mut report),Some(2));
        assert!(report.is_none());
    }
}
"""
original = cut / live
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="serve-borrow-", dir=generated) as scratch:
    scratch = Path(scratch)
    source = scratch / "driver.rs"
    output = scratch / ("probe.exe" if sys.platform=="win32" else "probe")
    source.write_text(driver(selection(original)))
    refused = subprocess.run([rustc, "--edition=2021", source, "-o", output], capture_output=True, text=True)
    assert refused.returncode and "E0515" in refused.stderr, refused.stderr
    source.write_text(driver(selection(live)))
    subprocess.run([rustc, "--edition=2021", source, "-o", output], check=True)
    subprocess.run([output], check=True, timeout=5)
print("Pinned rustc reproduced E0515 on the retained ingress and passed the corrected checkout path and two refusal cases")
