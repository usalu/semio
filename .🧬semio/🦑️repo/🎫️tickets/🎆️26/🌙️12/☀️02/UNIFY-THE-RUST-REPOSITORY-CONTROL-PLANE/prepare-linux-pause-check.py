"""🧪 Compile just the production scheduler pause reducer and custody tests for the ARM64 Linux guest."""
import json
import os
import shutil
from pathlib import Path
import re
import subprocess
import sys

root = Path.cwd().resolve()
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
project = generated / "linux-pause-check"
project.mkdir(exist_ok=True)
scheduler = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler"
command = scheduler / "⌨️command/🦀️.rs"
contents = command.read_text()
prefix = contents[contents.index("const SCHEMA_TEXT"):contents.index("#[derive(Clone, Copy)]")].splitlines()
prefix = "\n".join(line for line in prefix if "static SEALED" not in line)
pause = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🦀️.rs"
writer = scheduler / "🔒️writer/🦀️.rs"
physical = (writer.parent / next(line for line in writer.read_text().splitlines() if "📁️physical" in line).split('"')[1]).resolve()

driver = f'''
#![allow(dead_code)]
mod scheduler {{
use serde_json::Value;
use std::sync::LazyLock;
type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;
#[path="{scheduler/'💾️store/🦀️.rs'}"] mod store;
#[path="{scheduler/'📸️snapshot/🦀️.rs'}"] mod snapshot;
#[path="{scheduler/'⏱️tick/🦀️.rs'}"] mod tick;
#[path="{pause}"] mod warden_pause;
mod writer {{
    #[path="{physical}"] mod physical;
    #[path="{writer.parent/'🚦️queue/🦀️.rs'}"] mod queue;
}}
'''

def absolute(match):
    return 'include_str!("' + str((command.parent / match[1]).resolve()) + '")'

(project / "lib.rs").write_text(driver + re.sub(r'include_str!\("([^"]+)"\)', absolute, prefix)+"\n}\n")
version = re.search(r'name = "serde_json"\nversion = "([^"]+)"', (root / "Cargo.lock").read_text())[1]
(project / "Cargo.toml").write_text(f'''
[workspace]

[package]
name = "linux-pause-check"
edition = "2024"
version = "0.0.0"

[lib]
path = "lib.rs"

[dependencies]
serde_json = "={version}"
''')
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
env = dict(os.environ, RUSTC=str(toolchain / "bin/rustc"), CARGO_HOME=str(generated / "cargo-home"),
           CARGO_BUILD_BUILD_DIR=str(project / "build"), CARGO_TARGET_DIR=str(project / "target"), CARGO_BUILD_JOBS="1", CARGO_PROFILE_DEV_DEBUG="0",
           RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="",
           CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"))
linux = len(sys.argv) == 1
target = "aarch64-unknown-linux-musl" if linux else "aarch64-apple-darwin"
result = subprocess.run([toolchain / "bin/cargo", "test", "--offline", f"--target={target}",
                         "--no-run", "--message-format=json", "--manifest-path", project / "Cargo.toml"],
                        cwd=project, env=env, stdout=subprocess.PIPE, timeout=120)
rows = [json.loads(line) for line in result.stdout.splitlines()]
for row in rows:
    if row["reason"] == "compiler-message":
        print(row["message"].get("rendered",""),end="",file=sys.stderr)
result.check_returncode()
path, = [Path(row["executable"]) for row in rows
         if row["reason"] == "compiler-artifact" and row.get("executable")
         and row["target"]["name"] == "linux_pause_check"]
destination = project / ("check" if linux else "check-macos")
shutil.copy2(path, destination)
print(destination)
if not linux:
    subprocess.run([destination, "--nocapture"], env=dict(env,TMPDIR=str(generated)), check=True, timeout=30)
