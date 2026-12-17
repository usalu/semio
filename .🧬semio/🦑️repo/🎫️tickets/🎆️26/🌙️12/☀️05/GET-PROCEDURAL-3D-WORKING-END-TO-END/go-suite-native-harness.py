from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import re

workspace = Path.cwd()
go = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/🐹️go"
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
log = workspace / ".cache/f/runs" / sys.argv[1] / "output.log"
required = {"serde", "serde_json", "semio_framework_hash", "semio_framework_schema_validator"}
externs = {}
paths = set()
native = set()
for line in log.read_text().splitlines():
    if not line.startswith('{"reason":'):
        continue
    artifact = json.loads(line)
    if artifact["reason"] == "compiler-artifact":
        name = artifact["target"]["name"]
        for filename in artifact["filenames"]:
            path = Path(filename)
            if path.exists():
                paths.add(path.parent)
                if name in required and path.suffix == ".rlib":
                    externs[name] = path
    if artifact["reason"] == "build-script-executed":
        native.update(artifact.get("linked_paths", []))
assert externs.keys() == required, externs

def rustpath(path):
    return json.dumps(str(path), ensure_ascii=False)

wrapper = f"""
#![allow(dead_code)]
pub const CANCELLED: i32 = 130;
fn unavailable() -> i32 {{ 75 }}
fn directory(path: &str) -> &str {{ path.rsplit_once('/').map_or("", |(dir, _)| dir) }}
mod go {{
    use super::{{CANCELLED, unavailable}};
    struct Context {{ goos: String, goarch: String, go_minor: usize, cgo: bool, tags: Vec<String> }}
    static POLICY: std::sync::LazyLock<serde_json::Value> =
        std::sync::LazyLock::new(|| serde_json::from_str(include_str!({rustpath(go.parent / "🔣️.json")})).unwrap());
    #[path = {rustpath(go / "📖️source/🦀️.rs")}] mod source;
    #[path = {rustpath(go / "🪆️overlay/🦀️.rs")}] mod overlay;
}}
"""
toolchain = re.search(r'^channel\s*=\s*"([^"]+)"', (workspace / "rust-toolchain.toml").read_text(), re.M)[1]
with tempfile.TemporaryDirectory(prefix="go-suite-", dir=generated) as directory:
    work = Path(directory)
    source = work / "test.rs"
    output = work / ("go-suite.exe" if os.name == "nt" else "go-suite")
    source.write_text(wrapper)
    args = ["rustup", "run", toolchain, "rustc", "--edition=2021", "--test", str(source), "-o", str(output)]
    for name, path in sorted(externs.items()):
        args.extend(["--extern", f"{name}={path}"])
        metadata = path.with_suffix(".rmeta")
        if metadata.is_file():
            args.extend(["--extern", f"{name}={metadata}"])
    for directory in sorted(paths):
        args.extend(["-L", "dependency=" + str(directory)])
    for directory in sorted(native):
        args.extend(["-L", directory])
    status = subprocess.run(args).returncode
    if status:
        raise SystemExit(status)
    subprocess.run([str(output), "go::overlay::tests", "--nocapture"], env={**os.environ, "SEMIO_TEST_ARTIFACT_DIR": str(work)}, check=True)
