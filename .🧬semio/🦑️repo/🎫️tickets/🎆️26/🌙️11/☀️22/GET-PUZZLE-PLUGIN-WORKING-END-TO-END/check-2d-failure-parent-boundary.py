"""🧳️ Run the current real failure owner against nested native causes and SQLite."""
import json
from pathlib import Path
import sqlite3
import subprocess
import tarfile

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "2d-failure-parent-boundary.json").read_text())
with sqlite3.connect(":memory:") as database:
    for row in fixture["transitions"]:
        (actual,) = database.execute("SELECT CASE WHEN ? = 0 THEN ? WHEN ? = 'source' THEN 'custody' ELSE 'returned' END", (row["grant"], row["state"], row["state"])).fetchone()
        assert actual == row["next"]
print("SQLite failure custody transitions: 4 passed", flush=True)
root = Path.cwd()
build = ticket / "🗑️generated/current-native/b/debug/build"
archive = tarfile.open(ticket / "🗑️generated/native-fingerprints-verified.tar")
members = {item.name: item for item in archive.getmembers() if item.isfile()}
index = {}
for name, item in members.items():
    if "/fingerprint/lib-" not in name or item.size != 16 or name.endswith(".json"):
        continue
    try:
        signature = int.from_bytes(bytes.fromhex(archive.extractfile(item).read().decode()), "little")
    except ValueError:
        continue
    index.setdefault(signature, []).append(name)
def dependency(name):
    entries = json.load(archive.extractfile(members[name + ".json"]))["deps"]
    result = {}
    for _, alias, _, signature in entries:
        if alias == "build_script_build":
            continue
        all_candidates = index.get(signature, ())
        candidates = [entry for entry in all_candidates if entry.endswith("/lib-" + alias)]
        if not candidates and len(all_candidates) == 1:
            candidates = all_candidates
        if len(candidates) != 1:
            raise RuntimeError(f"{alias}: {len(candidates)} matching archived fingerprints")
        result[alias] = candidates[0]
    return result
def library(name):
    path = Path(name)
    unit = path.parent.parent
    crate = path.name.removeprefix("lib-")
    for suffix in (".rlib", ".so", ".dylib", ".dll"):
        artifact = build / unit / "out" / f"lib{crate}-{unit.name}{suffix}"
        if artifact.is_file():
            return artifact
    raise FileNotFoundError(name)
anchor = "semio-s-artifact-puzzle-2d-snapshot/12218450944cc590/fingerprint/test-lib-semio_s_artifact_puzzle_2d_snapshot"
deps = dependency(anchor)
external = {name: deps[name] for name in ("semio_framework_value", "semio_s_artifact_puzzle_2d_records", "serde_json")}
graph = set()
def collect(name):
    if name in graph:
        return
    graph.add(name)
    if library(name).suffix == ".rlib":
        for child in dependency(name).values():
            collect(child)
for item in external.values():
    collect(item)
source = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/⚠️failure-custody/🦀️.rs"
output = ticket / "🗑️generated/2d-failure-parent-boundary"
output.mkdir(exist_ok=True)
harness = output / "failure-parent.rs"
harness.write_text("pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit; } } } } }\n" + f'#[path = {json.dumps(source.as_posix(), ensure_ascii=False)}] mod failure_custody;\n' + f'#[path = {json.dumps((ticket / "2d-failure-parent-boundary.rs").as_posix(), ensure_ascii=False)}] mod boundary;\n')
exe = output / "failure-parent-test"
args = [str(harness), "-o", str(exe), "--crate-name", "failure_parent_boundary", "--edition=2021", "--test", "-C", "debuginfo=0", "-Z", "threads=1", "--error-format=short"]
for name, item in external.items():
    artifact = library(item)
    if artifact.with_suffix(".rmeta").is_file():
        args += ["--extern", f"{name}={artifact.with_suffix('.rmeta')}"]
    args += ["--extern", f"{name}={artifact}"]
for directory in sorted({library(item).parent for item in graph}):
    args += ["-L", f"dependency={directory}"]
response = output / "failure-parent.args"
response.write_text("\n".join(args) + "\n")
rustc = root / ".cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin/rustc"
subprocess.run([rustc, f"@{response}"], check=True)
raise SystemExit(subprocess.run([exe, "--test-threads=1"]).returncode)
