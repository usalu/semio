"""🪟 Type-check the real Windows launch, pipe, and capture delegation without linking."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

repo = Path.cwd()
compiler = Path(sys.argv[1]).resolve(strict=True)
process = repo / "🧰️framework/🔨️modules/🏃️process"
record = process / "🏗️build/📜️run-record"
child = repo / "🧰️framework/🔨️modules/⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"
storage = repo / "🧰️framework/🔨️modules/📁️filesystem/🔐️private-directory/🪟️windows/🦀️.rs"
launcher = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs"

def between(source, first, after):
    start = source.index(first)
    return source[start:source.index(after, start + len(first))]

owner = (record / "🦀️.rs").read_text()
capture = (record / "🎚️capture/🦀️.rs").read_text()
shared = between(owner, "    pub fn finish_piped(", "    /// 🏁️ Closes the record")
fields = between(owner, "pub struct Run {", "impl Run {")
loss = between(capture, "#[derive(Clone, Copy)]", "pub(super) fn stream(")
relay = between(capture, "pub(super) fn relay(", "#[cfg(test)]")
dispatch = between(launcher.read_text(), "#[cfg(windows)]\npub(crate) fn run(", "#[cfg(test)]")
bootstrap = """
#![feature(windows_process_extensions_raw_attribute)]
#[cfg(not(windows))]
compile_error!("metadata must use a Windows target");
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdout, Command};
use std::sync::atomic::{AtomicBool, Ordering};
extern crate self as semio_framework_repo_profile;

pub fn enter(_: &str, _: Option<&str>) {}

struct Value;
impl std::ops::Index<&str> for Value {
    type Output = Value;
    fn index(&self, _: &str) -> &Value { self }
}
impl std::ops::IndexMut<&str> for Value {
    fn index_mut(&mut self, _: &str) -> &mut Value { self }
}
macro_rules! json {
    ({"stdout": $stdout:expr, "stderr": $stderr:expr $(,)?}) => {{
        let _: (Value, Value) = ($stdout, $stderr);
        Value
    }};
}
fn write_record(_: &Path, _: &Value) -> io::Result<()> { Ok(()) }
"""
modules = (f'#[path = "{record / "🧵️tee/🦀️.rs"}"] mod tee;\n'
           f'#[path = "{child}"] mod windows_child;\n'
           f'#[path = "{storage}"] mod private_windows;\n')
support = ("mod capture {\nuse super::{tee, Value};\nuse std::os::windows::io::AsRawHandle as Pipe;\n"
           + loss + "pub(super) fn stream(_: &str, _: Option<&str>, _: Option<Loss>) -> Value { Value }\n"
           + relay + "}\n")
boundary = ("impl Run {\n"
            "fn copy_chunk(&mut self, _: &[u8]) -> Option<capture::Loss> { None }\n"
            "fn finish(self, _: i32) {}\n"
            + shared + "}\n")
source = bootstrap + modules + support + fields + boundary + dispatch
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="win-capture-metadata-", dir=generated) as work:
    temporary = Path(work).resolve()
    env = {**os.environ, "TMPDIR": str(temporary), "TMP": str(temporary), "TEMP": str(temporary)}
    for target in ("x86_64-pc-windows-gnu", "x86_64-pc-windows-gnullvm"):
        installed = compiler.parent.parent / "lib/rustlib" / target / "lib"
        if not any(installed.glob("libstd-*.rlib")):
            raise SystemExit(f"{target} standard library is unavailable")
        subprocess.run([compiler, "--target", target, "--crate-name", "capture_metadata", "--crate-type=lib",
                        "--edition=2021", "--emit=metadata", "-Adead_code", "-Aunused_imports",
                        "-o", str(temporary / f"{target}.rmeta"), "-"],
                       input=source, text=True, check=True, env=env)
        print(f"{target}: real Windows launcher, pipe relay, Job Object and capture delegation type-checked")
