"""🧩 Rebuild the warmed Puzzle browser core and record its input and result identities."""

from argparse import ArgumentParser
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

parser = ArgumentParser()
mode = parser.add_mutually_exclusive_group()
mode.add_argument("--plan", action="store_true")
mode.add_argument("--unit-graph", action="store_true")
parser.add_argument("--managed", action="store_true")
options = parser.parse_args()

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
lane = generated / "current-wasm"
core = lane / "t/wasm32-unknown-unknown/prototype/semio_hub_puzzle_component.wasm"
profile_source = ticket / "p4-profile.ts"
sys.dont_write_bytecode = True
from puzzle_source_snapshot import materialize, snapshot_base
from puzzle_source_witness import capture_source_identity, require_source_identity

source, snapshot_digests = materialize(root, snapshot_base(root, "pb"), (profile_source,))
browser_inputs = (source / profile_source.relative_to(root),)
owner = source / "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust"
depfile = core.with_suffix(".d")
before = capture_source_identity(source, browser_inputs, depfile)
if options.plan:
    print(f"Witnessing {len(before)} browser-core inputs")
    raise SystemExit(0)
suffix = ".exe" if os.name == "nt" else ""
pin = tomllib.loads((source / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
managed_cache = root / ".cache/b/t/m/r"
managed = sorted(managed_cache.glob(f"*/toolchains/{pin}-*/bin"))
matching = [directory for directory in managed if (directory / f"cargo{suffix}").is_file() and
            (directory.parent / "lib/rustlib/wasm32-unknown-unknown/lib").is_dir()]
if len(matching) == 1:
    toolchain, = matching
else:
    command = ["repo", "tools", "exec", "--light", "rustc", "--", "--print", "sysroot"]
    sysroot = Path(subprocess.check_output(command, text=True).strip())
    toolchain = sysroot / "bin"
print(f"Using pinned Cargo from {toolchain}", flush=True)
environment = {
    **os.environ,
    "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"),
    "CARGO_INCREMENTAL": "0",
    "CARGO_BUILD_BUILD_DIR": str(lane / "b"),
    "CARGO_TARGET_DIR": str(lane / "t"),
    "RUSTC": str(toolchain / f"rustc{suffix}"),
    "RUSTC_WRAPPER": "",
    "ZIG_GLOBAL_CACHE_DIR": str(generated / "zig"),
    "ZIG_LOCAL_CACHE_DIR": str(generated / "zig-local"),
    "PATH": os.pathsep.join((str(toolchain), os.environ["PATH"])),
}
packages = (
    "semio-plugin-actor-input-decoder",
    "semio-plugin-actor-input-wire",
    "semio-hub-puzzle",
    "semio-s-artifact-puzzle-3d-model",
)
selectors = subprocess.check_output(
    ["repo", "tools", "exec", "--light", "bun", "--", str(browser_inputs[0])], text=True,
).splitlines()
assert selectors
arguments = [argument for selector in selectors for argument in ("--config", selector)]
for package in packages:
    flags = ["-Zno-parallel-backend"]
    if package == "semio-hub-puzzle":
        flags.append("-Zthreads=1")
    arguments.extend(("--config", f'profile.prototype.package."{package}".rustflags={json.dumps(flags)}'))

print(f"Witnessing {len(before)} browser-core inputs", flush=True)
extra = ["-Z", "unstable-options", "--unit-graph"] if options.unit_graph else []
cargo = ["repo", "tools", "exec", "--light", "cargo", "--"] if options.managed else [toolchain / f"cargo{suffix}"]
subprocess.run(
    [*cargo, "rustc", "--offline", "--locked", "--lib", "--profile", "prototype",
     "--target", "wasm32-unknown-unknown", "--jobs", "1", "-Z", "profile-rustflags",
     *arguments, "--config",
     'target.wasm32-unknown-unknown.rustflags=["-Csymbol-mangling-version=hashed","-Zunstable-options"]', *extra],
    env=environment, cwd=owner, check=True,
)
if options.unit_graph:
    raise SystemExit(0)
require_source_identity(source, before, browser_inputs, depfile, snapshot_digests)
with core.open("rb") as stream:
    digest = file_digest(stream, "sha256").hexdigest()
receipt = {"core": core.relative_to(root).as_posix(), "sha256": digest, "sources": before}
(generated / "codex-current-browser-core-dec02.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(f"Current browser core SHA-256 {digest}", flush=True)
