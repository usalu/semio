"""🧊️ Resume the exact browser prototype build with the pinned Cargo and privately copied artifacts."""
import json
import os
from pathlib import Path
import sys

output = Path(__file__).resolve().parent / "🗑️generated" / "native-wgpu"
snapshot = json.loads((output / "managed-job.json").read_text(encoding="utf-8"))
settings = dict(snapshot["environment"])
argv = snapshot["argv"]
cargo = Path(argv[0])
rustc = cargo.with_name("rustc" + cargo.suffix)
build_dir = str(output / "build")
target_dir = str(output / "target")
jobs = int(sys.argv[1]) if len(sys.argv) > 1 else 1
if jobs not in (1, 2) or not rustc.is_file():
    raise SystemExit("The selected native build requires the pinned compiler and one or two jobs")

old_build = f'build.build-dir="{settings["CARGO_BUILD_BUILD_DIR"]}"'
flags = [f'build.build-dir="{build_dir}"' if arg == old_build else arg for arg in argv[1:]]
environment = dict(os.environ, **settings)
environment.update(
    RUSTC=str(rustc),
    RUSTC_WRAPPER="",
    RUSTC_WORKSPACE_WRAPPER="",
    CARGO_TARGET_DIR=target_dir,
    CARGO_BUILD_BUILD_DIR=build_dir,
    PATH=str(cargo.parent) + os.pathsep + environment.get("PATH", ""),
)
command = ["repo", "tools", "exec", "--light", "cargo", "--", *flags, "--offline", "--locked", f"-j{jobs}", "-vv"]
print(f"Resuming the browser prototype build in {target_dir} through {cargo}", flush=True)
os.execvpe(command[0], command, environment)
