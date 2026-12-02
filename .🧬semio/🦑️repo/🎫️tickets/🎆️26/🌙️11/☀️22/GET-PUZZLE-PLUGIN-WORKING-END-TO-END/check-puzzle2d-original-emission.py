"""🧩 Validate the new real Puzzle 2D law against the cached declared Cargo dependency graph."""

from functools import lru_cache
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
ticket = Path(__file__).resolve().parent
previous = ticket / "codex-2d-owned-trace-link.py"
context = {"__file__": str(previous)}
exec(compile(previous.read_text().split('\nunit = artifact /', 1)[0], str(previous), "exec"), context)
lookup = "--lookup" in sys.argv[1:]
mode = set(sys.argv[1:]) - {"--lookup"}
standard = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
if lookup:
    package, variant = "semio-s-artifact-puzzle-2d-snapshot", "7b0ec6f637485837"
    folder = standard / "🧬️schema/📸️snapshot"
else:
    package, variant = "semio-s-artifact-puzzle-2d-unit-tests", "ac5fa16908438c1f"
    folder = standard / "✏️editor/🧪️tests/🔬️unit"
crate = package.replace("-", "_")
owner = folder / "📦️packages/🦀️rust"
manifest = tomllib.loads((owner / "Cargo.toml").read_text())
source = (owner / manifest["lib"]["path"]).resolve()
fingerprint = context["build"] / package / variant / "fingerprint" / f"test-lib-{crate}.json"
resolve = context["dependencies"]
linked_library = context["library"]
metadata_only = bool(mode & {"--check", "--plan"})
direct = dict(resolve(fingerprint))


def library(record):
    try:
        return linked_library(record)
    except FileNotFoundError:
        candidate = record.parents[1] / "out" / f"lib{name(record)}-{record.parents[1].name}.rmeta"
        if metadata_only and candidate.is_file():
            return candidate
        raise


@lru_cache(None)
def closure(record):
    file = library(record)
    if file.suffix not in (".rlib", ".rmeta"):
        return {record}
    dependency_record = record.with_suffix(".json")
    if metadata_only and not dependency_record.is_file():
        return {record}
    return {record}.union(*(closure(child) for _, child in resolve(dependency_record)))


def name(record):
    return record.name.removeprefix("lib-")


cone = set().union(*(closure(record) for record in direct.values()))
for alias in manifest["dev-dependencies"]:
    dependency = alias.replace("-", "_")
    if dependency in direct:
        continue
    candidates = [record for record in cone if name(record) == dependency]
    if not candidates:
        candidates = [
            record for records in context["index"].values() for record in records
            if name(record) == dependency and all(child in cone for _, child in resolve(record.with_suffix(".json")))
        ]
    record, = candidates
    direct[dependency] = record
    cone.update(closure(record))
    print("Additional exact native dependency", alias, record.parents[1].name)
print(f"Resolved {len(direct)} native dependencies and {len(cone)} anchored units", flush=True)
if "--plan" in mode:
    raise SystemExit(0)

output = context["output"] / ("puzzle2d-borrowed-lookup" if lookup else "puzzle2d-original-emission")
output.mkdir(exist_ok=True)
exe = output / ("puzzle2d-emission.exe" if os.name == "nt" else "puzzle2d-emission")
workspace = (owner / manifest["package"]["workspace"]).resolve()
workspace_package = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["package"]


def package_field(key):
    value = manifest["package"][key]
    return workspace_package[key] if isinstance(value, dict) else value


args = [str(source), "--test", "--crate-name", crate, "--edition", package_field("edition"),
        "-C", "debuginfo=0", "-Z", "threads=1", "-Z", "no-parallel-backend", "--error-format=short", "--cap-lints=allow"]
if metadata_only:
    args += ["--emit=metadata", "-o", str(output / "check.rmeta")]
else:
    args += ["-o", str(exe)]
    if sys.platform == "linux":
        args += ["-C", "link-arg=-Wl,--strip-debug"]
for feature in json.loads(json.loads(fingerprint.read_text())["features"]):
    args += ["--cfg", f'feature="{feature}"']
for alias, record in direct.items():
    file = library(record)
    if file.suffix == ".rlib" and file.with_suffix(".rmeta").is_file():
        args += ["--extern", f"{alias}={file.with_suffix('.rmeta')}"]
    args += ["--extern", f"{alias}={file}"]
directories = {library(record).parent for record in cone}
if metadata_only:
    directories.update(context["build"].glob("*/*/out"))
for directory in sorted(directories):
    args += ["-L", f"dependency={directory}"]
response = output / "rustc.args"
response.write_text("\n".join(args) + "\n")
env = {**os.environ, "CARGO_MANIFEST_DIR": str(owner), "CARGO_MANIFEST_PATH": str(owner / "Cargo.toml"),
       "CARGO_PKG_NAME": package, "CARGO_PKG_VERSION": package_field("version"), "RUST_MIN_STACK": "134217728"}
if lookup:
    watched = (source, folder / "🔎️lookup/🫳️borrowed/🦀️.rs", folder / "🔎️lookup/🧪️tests/🦀️.rs",
               standard / "🧪️tests/🧫️fixtures/📸️snapshot/🔎️lookup/🔣️.json")
else:
    watched = (source, folder / "📤️original-emission/🦀️.rs", folder / "📤️original-emission/🔣️.json")
hashes = [sha256(path.read_bytes()).hexdigest() for path in watched]
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", f"@{response}"], cwd=owner, env=env, check=True)
assert hashes == [sha256(path.read_bytes()).hexdigest() for path in watched], "Test sources changed during verification"
if metadata_only:
    raise SystemExit(0)
if lookup:
    filter_name = "borrowed_"
    tests = subprocess.check_output([exe, filter_name, "--list"], cwd=owner, env=env, text=True)
    assert all(f"{name}: test" in tests for name in (
        "borrowed_identity_quotes_the_atomic_binding_frontier", "borrowed_comparison_quotes_bindings_and_scan_window",
        "borrowed_node_lookup_advances_from_its_quoted_frontier",
    )), tests
    raise SystemExit(subprocess.run([exe, filter_name, "--test-threads=1"], cwd=owner, env=env).returncode)
filter_name = "original_node_emission_publishes_and_undoes_with_exact_receipts"
tests = subprocess.check_output([exe, filter_name, "--list"], cwd=owner, env=env, text=True)
name, = [line.removesuffix(": test") for line in tests.splitlines() if line.endswith(": test")]
raise SystemExit(subprocess.run([exe, "--exact", name, "--test-threads=1"], cwd=owner, env=env).returncode)
