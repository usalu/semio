"""🧪 Run the exact CLI Cargo generator on the before and after script sources under the Windows profile."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
relative = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust")
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
deps = generated / "entry/debug/deps"

def library(name):
    return max(deps.glob(f"lib{name}-*.rlib"), key=lambda path: path.stat().st_mtime)

for label, root in [("before", Path(sys.argv[1])), ("after", Path.cwd())]:
    manifest = root / relative
    work = generated / f"windows-warden-generated-{label}"
    work.mkdir(exist_ok=True)
    out = work / "out"
    out.mkdir(exist_ok=True)
    binary = work / "generator"
    env = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest), OUT_DIR=str(out), TARGET="x86_64-pc-windows-msvc",
               CARGO_CFG_WINDOWS="", CARGO_CFG_TARGET_OS="windows", CARGO_CFG_TARGET_ENV="msvc", CARGO_CFG_TARGET_ARCH="x86_64")
    subprocess.run([toolchain / "rustc", "--edition=2021", manifest / "build.rs", "-L", f"dependency={deps}",
                    "--extern", f"serde={library('serde')}", "--extern", f"serde_json={library('serde_json')}", "-o", binary],
                   cwd=manifest, env=env, check=True, timeout=60)
    subprocess.run([binary], cwd=manifest, env=env, check=True, timeout=60, stdout=subprocess.DEVNULL)
    data = {path.name: path.read_bytes() for path in out.iterdir() if path.is_file() and not path.name.startswith(".")}
    print(json.dumps({"capture": label, "outputs": {name: {"bytes": len(content), "lines": len(content.split(b"\n")),
          "sha256": hashlib.sha256(content).hexdigest()} for name, content in data.items()}}))
