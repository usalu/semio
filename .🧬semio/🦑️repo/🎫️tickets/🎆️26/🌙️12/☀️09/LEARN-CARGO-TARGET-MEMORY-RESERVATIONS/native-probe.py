"""📊 Compile the Rust ledger reader in a small Cargo workspace and compare a live target."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
reader = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📈️memory-peaks/🦀️.rs")
workspace = generated / "native-probe"
workspace.mkdir(exist_ok=True)
source = workspace / "main.rs"
source.write_text(
    "#[path = " + json.dumps(os.path.relpath(reader, workspace), ensure_ascii=False) + """] mod reader;
fn main() {
    let directory = std::env::args_os().nth(1).unwrap();
    let rows = reader::estimates(std::path::Path::new(&directory), &|| false, &|path, _, _| {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    }).unwrap();
    println!("{}", serde_json::to_string(&rows).unwrap());
}
""",
    encoding="utf-8",
)
hash_crate = Path("🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust").resolve()
manifest = workspace / "Cargo.toml"
manifest.write_text(f"""
[package]
name = "semio-host-memory-native-probe"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "semio-host-memory-native-probe"
path = "main.rs"

[dependencies]
serde_json = "=1.0.149"
semio-framework-hash = {{path = {json.dumps(hash_crate.as_posix(), ensure_ascii=False)}}}

[workspace]
""", encoding="utf-8")
cargo = Path(sys.argv[1])
rustc = cargo.with_name("rustc.exe" if os.name == "nt" else "rustc")
environment = {**os.environ, "RUSTC": str(rustc), "RUSTC_WRAPPER": "", "RUSTC_WORKSPACE_WRAPPER": "",
               "CARGO_HOME": sys.argv[2], "CARGO_TARGET_DIR": str(workspace / "target"),
               "CARGO_BUILD_BUILD_DIR": str(workspace / "build")}
for key in ["SEMIO_HOST_CAPACITY", "SEMIO_HOST_CAPACITY_GRANT", "SEMIO_HOST_CAPACITY_PLAN"]:
    environment.pop(key, None)
command = ["repo", "capacity", "run", "--memory=1024", "--", str(cargo), "run", "--offline", "--quiet",
           "--manifest-path", str(manifest), "--", sys.argv[3]]
native_rows = json.loads(subprocess.check_output(command, env=environment))
status_rows = json.loads((generated / "after-second.json").read_text())["memoryPeaks"]
def probe(rows):
    return next(row for row in rows if "semio-host-memory-live-probe" in row["target"]["packages"])
assert probe(native_rows) == probe(status_rows), (probe(native_rows), probe(status_rows))
print(json.dumps(probe(native_rows), ensure_ascii=False))
