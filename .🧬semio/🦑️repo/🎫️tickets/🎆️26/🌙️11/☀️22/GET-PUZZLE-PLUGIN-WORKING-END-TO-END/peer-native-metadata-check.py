"""🧪️ Check current peer source against the exact retained native peer dependency identities."""
from pathlib import Path
import os
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source = Path.cwd() / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer/🦀️.rs"
manifest = source.parent / "📦️packages/🦀️rust"
base = generated / "n2/b/debug/build"
output = generated / "peer-native-meta"
identities = {
    "semio-os-kernel": "96308c1132ad8aad",
    "semio-framework-value": "68545d9b1778a3bb",
    "semio-framework-value-native-owned": "e0e7f4652ce440ab",
    "semio-framework-async": "408539a9745f1d1b",
    "semio-framework-job": "8441f2637a205dca",
    "semio-framework-value-retirement-owner": "938f3506b4018ccc",
    "semio-plugin-decl-views": "64142087b2bc9c49",
    "semio-framework": "4cd16c30f36c9932",
    "semio-plugin-ownership": "167f689b2e1f2877",
    "semio-plugin-decl-app": "4c0b7283254a652c",
}
args = ["--crate-name", "semio_plugin_peer", "--edition=2021", str(source), "--crate-type", "lib", "--emit=metadata", "-Z", "threads=1", "--out-dir", str(output)]
for name, identity in identities.items():
    alias = name.replace("-", "_")
    artifact = base / name / identity / "out" / f"lib{alias}-{identity}.rmeta"
    if not artifact.is_file():
        raise SystemExit(f"missing retained native metadata: {artifact}")
    args.extend(("--extern", f"{alias}={artifact}"))
for directory in sorted(base.glob("*/*/out")):
    if directory.is_dir():
        args.extend(("-L", f"dependency={directory}"))
output.mkdir(exist_ok=True)
response = output / "rustc.args"
response.write_text("\n".join(args) + "\n")
environment = dict(os.environ, SEMIO_LANGUAGE="en", XDG_CACHE_HOME="/tmp/semio-puzzle-cache", CARGO_MANIFEST_DIR=str(manifest), CARGO_MANIFEST_PATH=str(manifest / "Cargo.toml"), CARGO_PKG_NAME="semio-plugin-peer", CARGO_PKG_VERSION="0.1.0")
command = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", f"@{response}"]
print("command:", *command, flush=True)
print("exact retained dependencies:", len(identities), "search directories:", (len(args) - 11 - 2 * len(identities)) // 2, flush=True)
raise SystemExit(subprocess.run(command, env=environment).returncode)
