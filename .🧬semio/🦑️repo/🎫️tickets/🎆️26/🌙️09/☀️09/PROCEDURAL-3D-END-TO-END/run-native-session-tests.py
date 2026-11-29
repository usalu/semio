"""🧪 Run the Session and procedural app tests with the pinned compiler and repository prototype profile."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = Path.cwd()
output = ticket / "🗑️generated"
arguments = sys.argv[1:]
manifest = "✏️s/Cargo.toml"
package = "semio-s-spatial-kernel-semio-session"
if arguments[:1] == ["--generation3d-app-laws"]:
    arguments = arguments[1:]
    manifest = "✏️s/🧑‍💻dev/🧩️composition/Cargo.toml"
    package = "semio-s-composition-laws"
if arguments[:1] == ["--brep-tessellation-laws"]:
    arguments = arguments[1:]
    manifest = "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml"
    package = "semio-s-plugin-flow-brep-tessellation"
if arguments[:1] == ["--brep-arena-laws"]:
    arguments = arguments[1:]
    manifest = "🧰️framework/Cargo.toml"
    package = "semio-framework-3d-brep-representation"
if arguments[:1] == ["--history-index-laws"]:
    arguments = arguments[1:]
    manifest = "🧰️framework/Cargo.toml"
    package = "semio-framework-replication-history-index"
if arguments[:1] == ["--recorded-math-resume-laws"]:
    arguments = ["--test", "recorded-math-resume", *arguments[1:]]
    manifest = "Cargo.toml"
    package = "semio-os-flow-host-laws"
if arguments[:1] == ["--flow-evaluation-capacity-law"]:
    arguments = arguments[1:]
    manifest = "Cargo.toml"
    package = "semio-os-flow-extensions"
rustc = Path(subprocess.check_output(["rustup", "which", "rustc"], text=True).strip())
cargo = rustc.with_name("cargo" + rustc.suffix)
work = output / ("native-app-laws" if package == "semio-s-composition-laws" else "native-session")
target = next(line[6:] for line in subprocess.check_output([rustc, "-vV"], text=True).splitlines() if line.startswith("host: "))
profile_module = "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts"
selection = {"version": 1, "mode": "prototype", "target": target, "producer": "artifact", "operation": "test"}
query = f"""
import {{renderCargoProfileConfigurationV1, appendCargoProfileSelectorsV1}} from {json.dumps(profile_module)};
const policy = renderCargoProfileConfigurationV1({json.dumps(selection)}, {json.dumps(manifest)}, "repository");
console.log(JSON.stringify(appendCargoProfileSelectorsV1([], policy)));
"""
options = json.loads(subprocess.check_output(["repo", "tools", "exec", "--light", "bun", "--", "-e", query], text=True))
environment = dict(os.environ, RUSTC=str(rustc), RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="",
                   CARGO_HOME=str(root / ".cache/b/r/m/cargo/home"), CARGO_INCREMENTAL="0",
                   CARGO_TARGET_DIR=str(work), CARGO_BUILD_BUILD_DIR=str(work / "build"))
if package == "semio-s-composition-laws":
    environment.setdefault("RUST_MIN_STACK", "134217728")
command = [str(cargo), "test", "--manifest-path", manifest, "-p", package,
           "--profile", "prototype", "--offline", "--locked", "-j1", *options, *arguments]
if os.environ.get("SEMIO_NATIVE_SOURCE_ROOT"):
    source = Path(os.environ["SEMIO_NATIVE_SOURCE_ROOT"]).resolve(strict=True)
    if (source / ".procedural-compiler-owner").read_text() != str(output):
        raise RuntimeError("The input volume does not belong to this ticket")
    environment["SEMIO_OFFLOAD_INPUT_ROOT"] = str(source)
    os.chdir(source)
os.execve(cargo, command, environment)
