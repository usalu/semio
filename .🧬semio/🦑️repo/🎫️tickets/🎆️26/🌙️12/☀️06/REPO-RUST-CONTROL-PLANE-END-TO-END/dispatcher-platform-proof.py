from json import dumps
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory


modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
dispatcher = modules / "⌨️cli/🚦️dispatcher/🦀️.rs"
front = modules / "🔌️mcp/🛡️front/🦀️.rs"
windows_child = Path("🧰️framework/🔨️modules/⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs").resolve()
targets = ("aarch64-unknown-linux-musl", "x86_64-pc-windows-gnullvm")


def check(target, crate, filename, output, source=None):
    operation = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021",
                 "--target", target, "--crate-name", crate, "--crate-type=rlib",
                 "--emit=metadata", "-o", str(output), str(filename)]
    run(operation, check=True, input=source, text=True)


raw = dispatcher.read_text()
start = chr(10) + "#[cfg(unix)]" + chr(10) + "fn handoff"
assert raw.count(start) == 1
adapter = raw[raw.index(start):]
assert adapter.count("#[cfg(windows)]") == 1
header = f"""#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute))]
#![allow(dead_code)]
#[cfg(windows)]
extern crate self as semio_framework_process_owned_child;
#[cfg(windows)]
#[path = {dumps(str(windows_child), ensure_ascii=False)}]
pub mod windows_child;
use std::io;
use std::process::Command;
"""
with TemporaryDirectory(prefix="pf", dir=Path(__file__).parent / "🗑️generated") as directory:
    scratch = Path(directory)
    for target in targets:
        check(target, "semio_framework_repo_mcp_front", front, scratch / "front.rmeta")
        check(target, "dispatcher_platform_handoff", "-", scratch / "handoff.rmeta", header + adapter)
        print(f"{target}: exact MCP front and dispatcher handoff compiled to metadata", flush=True)
