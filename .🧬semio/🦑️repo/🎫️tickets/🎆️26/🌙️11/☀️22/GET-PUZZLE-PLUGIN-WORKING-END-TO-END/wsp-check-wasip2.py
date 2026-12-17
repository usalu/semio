"""🧩 Build (snapshot lane, direct pinned Cargo) the current Puzzle guest in the warmed WASIp2 target through Repo-managed tools."""

from argparse import ArgumentParser
from hashlib import file_digest
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
lane = generated / "builder/lane-wasip2"
parser = ArgumentParser()
parser.add_argument("--source-stamp", type=Path)
parser.add_argument("--plan", action="store_true")
parser.add_argument("--typecheck", action="store_true")
options = parser.parse_args()
sys.dont_write_bytecode = True
from puzzle_source_snapshot import materialize, snapshot_base
from puzzle_source_witness import capture_source_identity, require_source_identity

source, snapshot_digests = materialize(root, snapshot_base(root, "p2"), (ticket / "p5-profile.ts",))
profile_inputs = (source / (ticket / "p5-profile.ts").relative_to(root),)
artifact = lane / "t/wasm32-wasip2/prototype/semio_hub_puzzle_component.wasm"
depfile = artifact.with_suffix(".d")
watched = capture_source_identity(source, profile_inputs, None if options.typecheck else depfile)


def source_receipt(identity):
    return "".join(f"{digest}\t{filename}\n" for filename, digest in identity.items())


if options.plan:
    print(f"Witnessing {len(watched)} WASIp2 inputs")
    raise SystemExit(0)

if options.source_stamp:
    receipt = source_receipt(watched)
    options.source_stamp.write_text(receipt, encoding="utf-8")
repo_tool = ["repo", "tools", "exec", "--light"]
extension = ".exe" if os.name == "nt" else ""
pin = tomllib.loads((source / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
managed_cache = root / ".cache/b/t/m/r"
matching = [directory for directory in managed_cache.glob(f"*/toolchains/{pin}-*/bin")
            if (directory / f"cargo{extension}").is_file() and
            (directory.parent / "lib/rustlib/wasm32-wasip2/lib").is_dir()]
if len(matching) == 1:
    toolchain, = matching
else:
    command = [*repo_tool, "rustc", "--", "--print", "sysroot"]
    toolchain = Path(subprocess.check_output(command, text=True).strip()) / "bin"
rustc = toolchain / f"rustc{extension}"
assert (toolchain / f"cargo{extension}").is_file() and rustc.is_file(), toolchain
print(f"Using Repo-managed Cargo with the pinned toolchain from {toolchain}", flush=True)
cargo = [str(toolchain / f"cargo{extension}")]
selectors = subprocess.check_output([*repo_tool, "bun", "--", str(profile_inputs[0])], text=True).splitlines()
assert selectors
for leaf in ("guest-tmp", "guest-zig", "guest-zig-local"):
    (generated / leaf).mkdir(exist_ok=True)
environment = {
    **os.environ,
    "RUSTC": str(rustc),
    "RUSTC_WRAPPER": "",
    "PATH": os.pathsep.join((str(toolchain), os.environ["PATH"])),
    "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"),
    "CARGO_TARGET_DIR": str(lane / "t"),
    "CARGO_BUILD_BUILD_DIR": str(lane / "b"),
    "CARGO_INCREMENTAL": "0",
    "CARGO_PROFILE_DEV_DEBUG": "0",
    "CARGO_PROFILE_TEST_DEBUG": "0",
    "CARGO_PROFILE_DEV_OPT_LEVEL": "1",
    "CARGO_PROFILE_TEST_OPT_LEVEL": "1",
    "CARGO_PROFILE_DEV_CODEGEN_UNITS": "16",
    "CARGO_PROFILE_TEST_CODEGEN_UNITS": "16",
    "CARGO_PROFILE_DEV_DEBUG_ASSERTIONS": "true",
    "CARGO_PROFILE_DEV_OVERFLOW_CHECKS": "true",
    "RUST_MIN_STACK": "134217728",
    "TMPDIR": str(generated / "guest-tmp"),
    "ZIG_GLOBAL_CACHE_DIR": str(generated / "guest-zig"),
    "ZIG_LOCAL_CACHE_DIR": str(generated / "guest-zig-local"),
}
component = source / "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust"
profile = [argument for selector in selectors for argument in ("--config", selector)]
action = "check" if options.typecheck else "rustc"
filters = ["--offline", "--locked", "--lib", "--profile", "prototype", "--target", "wasm32-wasip2", "--jobs", "1"]
profile += ["--config", "profile.prototype.lto=false", "--config", "profile.prototype.package.semio-hub-puzzle.codegen-units=64"]
link = ["--verbose"] if options.typecheck else ["--", "-C", "link-arg=--max-memory=536870912", "-C", "link-arg=-zstack-size=8388608"]
subprocess.run([*cargo, action, *filters, *profile, *link], check=True, cwd=component, env=environment)

if options.source_stamp or not options.typecheck:
    require_source_identity(source, watched, profile_inputs, None if options.typecheck else depfile, snapshot_digests)

if options.typecheck:
    print("Current WASIp2 component and generated actor ABI typechecked", flush=True)
    raise SystemExit(0)

with artifact.open("rb") as stream:
    print("Current WASIp2 component SHA-256", file_digest(stream, "sha256").hexdigest(), flush=True)
