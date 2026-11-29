"""🧪 Runs the generation3d preview-eval package laws with the pinned compiler and the repository prototype profile, one rustc job at a time."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = Path.cwd()
manifest = "✏️s/🧑‍💻dev/🧩️composition/Cargo.toml"
package = "semio-s-artifact-procedural-3d-preview-eval"
rustc = Path(subprocess.check_output(["rustup", "which", "rustc"], text=True).strip())
cargo = rustc.with_name("cargo" + rustc.suffix)
work = ticket / "🗑️generated" / "native-preview-eval"
target = next(line[6:] for line in subprocess.check_output([rustc, "-vV"], text=True).splitlines() if line.startswith("host: "))
profile_module = "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts"
selection = {"version": 1, "mode": "prototype", "target": target, "producer": "artifact", "operation": "test"}
query = f"""
import {{renderCargoProfileConfigurationV1, appendCargoProfileSelectorsV1}} from {json.dumps(profile_module)};
const policy = renderCargoProfileConfigurationV1({json.dumps(selection)}, {json.dumps(manifest)}, "repository");
console.log(JSON.stringify(appendCargoProfileSelectorsV1([], policy)));
"""
options = json.loads(subprocess.check_output(["repo", "tools", "exec", "--light", "bun", "--", "-e", query], text=True))
environment = dict(os.environ, RUSTC=str(rustc), RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="", CARGO_HOME=str(root / ".cache/b/r/m/cargo/home"), CARGO_INCREMENTAL="0", CARGO_TARGET_DIR=str(work), CARGO_BUILD_BUILD_DIR=str(work / "build"), RUST_MIN_STACK="134217728")
command = [str(cargo), "test", "--manifest-path", manifest, "-p", package, "--lib", "--profile", "prototype", "--offline", "--locked", "-j1", *options, *sys.argv[1:]]
os.execve(cargo, command, environment)
