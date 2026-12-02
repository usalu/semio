"""🔗 Relink the receipt fixture against its completed native Cargo dependency graph."""

from functools import lru_cache
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
generated = Path(__file__).resolve().parent / "🗑️generated"
build = generated / "current-native/b/debug/build"
output = generated / "receipt-relink"
output.mkdir(exist_ok=True)
plugin = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
owner = plugin / "🧵️instance/👷️jobs/🧪️tests/🧷️declared-capture/📦️packages/🦀️rust"
manifest = tomllib.loads((owner / "Cargo.toml").read_text(encoding="utf-8"))
package = manifest["package"]
submitted, = (build / package["name"]).glob("*/fingerprint/invoked.timestamp")
fence = submitted.stat().st_mtime_ns
index = {}
packages = {}
for record in build.glob("*/*/fingerprint/lib-*.json"):
    marker = record.with_suffix("")
    if record.stat().st_mtime_ns >= fence or not marker.is_file():
        continue
    digest = marker.read_text().strip()
    if len(digest) != 16:
        continue
    index[int.from_bytes(bytes.fromhex(digest), "little")] = record
    packages.setdefault(record.parent.parent.parent.name, []).append(record)

@lru_cache(None)
def metadata(record):
    return json.loads(record.read_text(encoding="utf-8"))

@lru_cache(None)
def library(record):
    unit = record.parent.parent
    crate = record.stem.removeprefix("lib-")
    return next(
        item for item in (unit / "out").glob(f"*{crate}-{unit.name}.*")
        if item.suffix in {".rlib", ".so", ".dll", ".dylib"}
    )

@lru_cache(None)
def closure(record):
    if library(record).suffix != ".rlib":
        return {record}
    dependencies = [index[digest] for _, name, _, digest in metadata(record)["deps"] if name != "build_script_build"]
    return {record}.union(*(closure(dependency) for dependency in dependencies))

anchors = {
    "semio-plugin-instance-app": "5aa1344e998dff3d",
    "semio-plugin-instance-jobs": "c9767528c4866589",
    "semio-plugin-job": "da1e1e7b0c23f54a",
    "semio-os-kernel": "96308c1132ad8aad",
    "semio-plugin-instance-construction": "7b516f74d617da79",
}
cone = set()
for name, unit in anchors.items():
    record, = (entry for entry in packages[name] if entry.parent.parent.name == unit)
    cone.update(closure(record))

sources = [
    plugin / "👷️job/📨️emission/🎟️capture/🦀️.rs",
    plugin / "👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs",
    plugin / "👷️job/📨️emission/🎟️capture/🧪️tests/🔣️.json",
    owner.parent.parent / "native-store.rs",
    root / "🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs",
]
before = {path: sha256(path.read_bytes()).hexdigest() for path in sources}
exe = output / ("receipt-tests.exe" if os.name == "nt" else "receipt-tests")
args = [
    str((owner / manifest["lib"]["path"]).resolve()), "--test",
    "--crate-name", package["name"].replace("-", "_"), "--edition", package["edition"],
    "-C", "debuginfo=0", "-Z", "threads=1", "-Z", "no-parallel-backend",
    "--error-format=short", "--cap-lints=allow", "-o", str(exe),
]
if sys.platform == "linux":
    args += ["-C", "link-arg=-Wl,--strip-debug"]
for alias, dependency in manifest["dev-dependencies"].items():
    name = dependency.get("package", alias)
    required = set(dependency.get("features", []))
    record, = (
        candidate for candidate in packages[name]
        if candidate in cone and required <= set(json.loads(metadata(candidate)["features"]))
    )
    link = library(record)
    if link.with_suffix(".rmeta").is_file():
        args += ["--extern", f"{alias.replace('-', '_')}={link.with_suffix('.rmeta')}"]
    args += ["--extern", f"{alias.replace('-', '_')}={link}"]
    print(alias, record.parent.parent.name)
for directory in sorted({library(record).parent for record in cone}):
    args += ["-L", f"dependency={directory}"]

response = output / "rustc.args"
response.write_text("\n".join(args)+"\n", encoding="utf-8")
environment = {
    **os.environ,
    "CARGO_MANIFEST_DIR": str(owner),
    "CARGO_MANIFEST_PATH": str(owner / "Cargo.toml"),
    "CARGO_PKG_NAME": package["name"],
    "CARGO_PKG_VERSION": package["version"],
    "OUT_DIR": str(submitted.parent.parent / "out"),
    "RUST_MIN_STACK": "134217728",
}
print(f"Relinking receipt test with {len(cone)} anchored native dependencies", flush=True)
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", f"@{response}"],
               cwd=owner, env=environment, check=True)
assert before == {path: sha256(path.read_bytes()).hexdigest() for path in sources}, "Inputs changed during relink"
test = "original_emission_capture_tests::original_emission_fixed_receipt_birth_and_selected_retirement_keep_exact_native_receipts"
listed = subprocess.check_output([exe, "--list", "--exact", test], cwd=owner, env=environment, text=True)
assert test + ": test" in listed, listed
selection = [] if sys.argv[1:] == ["--all"] else ["--exact", test]
subprocess.run([exe, *selection, "--test-threads=1"], cwd=owner, env=environment, check=True)
