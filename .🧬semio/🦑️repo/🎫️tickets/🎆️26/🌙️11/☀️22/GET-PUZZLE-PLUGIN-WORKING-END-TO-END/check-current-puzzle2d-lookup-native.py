"""🔎 Build the current snapshot implementation and its original Rust lookup fixtures."""

from functools import lru_cache
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
reference = ticket / "codex-2d-owned-trace-link.py"
helpers = {"__file__": str(reference)}
exec(compile(reference.read_text().split("\nunit = artifact /", 1)[0], str(reference), "exec"), helpers)
build = helpers["build"]
output = helpers["output"] / "lookup-native-current"
dependency = helpers["dependencies"]
library = helpers["library"]
rustc = helpers["rustc"].with_suffix(".exe" if os.name == "nt" else "")
root = Path.cwd()
schema = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
snapshot = schema / "📸️snapshot"
owner = snapshot / "📦️packages/🦀️rust"
test_owner = schema / "📦️packages/🦀️rust"
crate = "semio_s_artifact_puzzle_2d_snapshot"
anchor = build / crate.replace("_", "-") / "12218450944cc590" / "fingerprint" / f"test-lib-{crate}.json"
source = owner / "🦀️.rs"
test_source = snapshot / "🔎️lookup/🧪️tests/🦀️.rs"
fixture = schema.parent / "🧪️tests/🧫️fixtures/📸️snapshot/🔎️lookup/🔣️.json"
direct = dict(dependency(anchor))


@lru_cache(None)
def closure(record):
    if library(record).suffix != ".rlib":
        return {record}
    return {record}.union(*(closure(child) for _, child in dependency(record.with_suffix(".json"))))


graph = set().union(*(closure(record) for record in direct.values()))
names = ("semio_framework_trace", "semio_framework_value", "serde_json", "semio_s_artifact_puzzle_2d_records")
test_direct = {name: direct[name] for name in names}
test_fixtures = "semio_framework_test_fixtures"
matches = [record for record in graph if record.name == f"lib-{test_fixtures}"]
if not matches:
    matches = [
        record for records in helpers["index"].values() for record in records
        if record.name == f"lib-{test_fixtures}" and library(record).suffix != ".rlib"
    ]
test_direct[test_fixtures] = max(matches, key=lambda item: item.stat().st_mtime)
records = test_direct["semio_s_artifact_puzzle_2d_records"].with_suffix(".json")
assert "testkit" in json.loads(json.loads(records.read_text())["features"]), records
graph.update(closure(test_direct[test_fixtures]))
print(f"Validated {len(direct)} direct dependencies and {len(graph)} reachable library units from the completed Cargo test", flush=True)
if sys.argv[1:] == ["--plan"]:
    raise SystemExit(0)

assert len(sys.argv) == 1
output.mkdir(exist_ok=True)
snapshot_library = output / f"lib{crate}-lookup_current.rlib"
exe = output / ("lookup.exe" if os.name == "nt" else "lookup")
harness = output / "lookup.rs"
harness.write_text(
    """pub use semio_s_artifact_puzzle_2d_snapshot::Puzzle2dSnapshot;
pub mod standards {
    pub mod v1 {
        pub mod subsets {
            pub mod any {
                pub mod schema {
                    pub mod lookup {
                        pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::lookup::*;
                    }
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::{records, testkit};
                }
            }
        }
    }
}
""" + f"#[path = {json.dumps(test_source.as_posix(), ensure_ascii=False)}]\nmod lookup_tests;\n",
    encoding="utf-8",
)
watched = (source, test_source, fixture, snapshot / "🔎️lookup/🦀️.rs", snapshot / "🔎️lookup/🫳️borrowed/🦀️.rs")
hashes = tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
directories = {library(record).parent for record in graph} | {output}


def compile_rust(file, destination, name, owning_package, external, flags):
    args = [str(file), "-o", str(destination), "--crate-name", name, "--edition=2024",
            "-C", "debuginfo=0", "-Z", "threads=1", "-Z", "no-parallel-backend",
            "--error-format=short", "--cap-lints=allow", *flags]
    for alias, artifact in external.items():
        artifact = library(artifact) if artifact != snapshot_library else artifact
        metadata = artifact.with_suffix(".rmeta")
        if artifact.suffix == ".rlib" and metadata.is_file():
            args.extend(("--extern", f"{alias}={metadata}"))
        args.extend(("--extern", f"{alias}={artifact}"))
    for directory in sorted(directories):
        args.extend(("-L", f"dependency={directory}"))
    response = output / f"{name}.args"
    response.write_text("\n".join(args) + "\n")
    environment = {**os.environ, "CARGO_MANIFEST_DIR": str(owning_package),
                   "CARGO_MANIFEST_PATH": str(owning_package / "Cargo.toml"),
                   "CARGO_PKG_NAME": name.replace("_", "-"), "CARGO_PKG_VERSION": "0.1.0",
                   "RUST_MIN_STACK": "134217728"}
    subprocess.run([rustc, f"@{response}"], cwd=owning_package, env=environment, check=True)


print("Compiling current snapshot library against the completed native dependency graph", flush=True)
features = sorted(set(json.loads(json.loads(anchor.read_text())["features"])) | {"testkit"})
flags = ["--crate-type=rlib", "-C", "metadata=lookup_current", "-C", "extra-filename=-lookup_current"]
flags.extend(item for feature in features for item in ("--cfg", f'feature="{feature}"'))
compile_rust(source, snapshot_library, crate, owner, direct, flags)
print("Linking the original lookup fixture module", flush=True)
link = ["--test", "-C", "link-arg=-Wl,--strip-debug"] if sys.platform == "linux" else ["--test"]
compile_rust(harness, exe, "lookup_native_current", test_owner, {**test_direct, crate: snapshot_library}, link)
assert hashes == tuple(sha256(path.read_bytes()).hexdigest() for path in watched), "An audited source changed during compilation"
listed = subprocess.check_output([exe, "borrowed_", "--list"], text=True)
expected = ("borrowed_identity_quotes_the_atomic_binding_frontier",
            "borrowed_comparison_quotes_bindings_and_scan_window",
            "borrowed_node_lookup_advances_from_its_quoted_frontier")
assert all(name + ": test" in listed for name in expected), listed
raise SystemExit(subprocess.run([exe, "--test-threads=1"], cwd=test_owner, check=False).returncode)
