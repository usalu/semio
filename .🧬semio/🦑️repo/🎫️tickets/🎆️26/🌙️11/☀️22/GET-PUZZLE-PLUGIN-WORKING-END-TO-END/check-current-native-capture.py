"""🧾 Run the declared-capture tests with Repo's pinned compiler and the warmed native target."""

from hashlib import sha256
import os
from pathlib import Path
import subprocess

root = Path.cwd()
generated = Path(__file__).resolve().parent / "🗑️generated"
modules = root / "🧰️framework/🛍️products/💻️os/🔨️modules"
plugin = modules / "🔌️plugin"
inputs = (
    plugin / "🏛️ownership/⚠️failure/🦀️.rs",
    plugin / "👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs",
    plugin / "👷️job/📨️emission/🎟️capture/🧪️tests/🔣️.json",
    plugin / "🧵️instance/👷️jobs/🧪️tests/🧷️declared-capture/native-store.rs",
    modules / "🏪️store/⚙️engine/🔭️derived-replay/📜️report-replay/🦀️.rs",
    root / "🧰️framework/🔨️modules/🧵️job/🛬️receiving/🪙️budget/🦀️.rs",
)
before = {path: sha256(path.read_bytes()).hexdigest() for path in inputs}
repo = ["repo", "tools", "exec", "--light"]
sysroot = Path(subprocess.check_output([*repo, "rustc", "--", "--print", "sysroot"], text=True).strip())
postfix = ".exe" if os.name == "nt" else ""
cargo = sysroot / "bin" / ("cargo" + postfix)
rustc = sysroot / "bin" / ("rustc" + postfix)
assert cargo.is_file() and rustc.is_file(), sysroot
env = {
    **os.environ,
    "RUSTC": str(rustc),
    "RUSTC_WRAPPER": "",
    "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"),
    "CARGO_BUILD_BUILD_DIR": str(generated / "current-native/b"),
    "CARGO_TARGET_DIR": str(generated / "current-native/t"),
    "ZIG_GLOBAL_CACHE_DIR": str(generated / "zig"),
    "ZIG_LOCAL_CACHE_DIR": str(generated / "zig-local"),
    "CARGO_INCREMENTAL": "0",
    "CARGO_PROFILE_TEST_DEBUG": "0",
    "RUSTFLAGS": "-Z threads=1 -C symbol-mangling-version=hashed -Z unstable-options",
    "RUST_MIN_STACK": "134217728",
}
for path, digest in before.items():
    print(digest, path.relative_to(root), flush=True)
result = subprocess.run(
    [cargo, "test", "--offline", "--locked", "--jobs", "1", "-p", "semio-plugin-declared-capture-tests",
     "--lib", "--", "--test-threads=1"], cwd=root, env=env,
)
changed = [path.relative_to(root) for path in inputs if before[path] != sha256(path.read_bytes()).hexdigest()]
for path in changed:
    print("Source changed during build:", path, flush=True)
raise SystemExit(result.returncode or bool(changed))
