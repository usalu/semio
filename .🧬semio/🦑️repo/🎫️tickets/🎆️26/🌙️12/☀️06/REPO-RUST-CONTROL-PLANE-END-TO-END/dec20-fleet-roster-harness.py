"""🧪 Run a single pinned, bounded std-only probe from supplied roster source in memory."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).resolve().parent
repo = ticket.parents[6]
payload = json.load(sys.stdin)
fixture = json.loads((repo / payload["fixture"]).read_text())
source = payload["readiness"]
selector = source[source.index("fn select_origin<"):source.index("\nfn valid_worker(")]
last = source[source.index("    if let Some(name) = exact { return row(name)"):source.index("\nfn report(")].strip()
assert last.endswith("}")
last = last.rsplit("}", 1)[0].strip()
last, n = re.subn(r'let parallelism = limits\["parallelism"\].*?;', "let parallelism = WIDTH;", last)
assert n == 1
store_source = (repo / "🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🦀️.rs").read_text()
store = store_source[store_source.index("pub fn read_with_deadline"):]
store = store.split("\n///", 1)[0]
assert "reader.recv_timeout" in store
template = (ticket / "dec20-fleet-roster-harness.rs").read_text()
parts = {
    "ROSTER_SOURCE": payload["roster"].split("#[cfg(test)]", 1)[0],
    "STORE_SOURCE": store,
    "SELECT_ORIGIN_SOURCE": selector,
    "SELECTION_SOURCE": last,
    "ORIGIN_VECTOR": "&" + json.dumps(fixture["origins"]),
    "SORTED_VECTOR": "&" + json.dumps(fixture["sorted"]),
    "FIRST_BATCH_VECTOR": "&" + json.dumps(fixture["firstBatch"]),
    "REVERSE_VECTOR": "&" + json.dumps(fixture["reverseCompletion"]),
    "WIDTH_VECTOR": str(fixture["parallelism"]),
}
for name, value in parts.items():
    marker = f"/* {name} */"
    assert template.count(marker) == 1, name
    template = template.replace(marker, value)
channel = tomllib.loads((repo / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
compiler = Path.home() / ".rustup/toolchains" / (channel + "-aarch64-apple-darwin") / "bin/rustc"
sdk = Path("/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk")
assert compiler.is_file() and sdk.is_dir()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="fleet-roster-", dir=generated) as scratch:
    binary = Path(scratch) / "check"
    environment = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": scratch}
    subprocess.run([compiler, "--edition=2021", "-Zthreads=1", "-Ccodegen-units=1", "-Cdebuginfo=0", "-Awarnings", "-", "-o", binary],
                   input=template, text=True, check=True, env=environment, timeout=30)
    subprocess.run([binary], check=True, env=environment, timeout=8)
