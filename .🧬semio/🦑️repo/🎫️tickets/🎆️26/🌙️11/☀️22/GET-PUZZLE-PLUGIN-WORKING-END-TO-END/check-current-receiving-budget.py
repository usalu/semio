"""🔭 Rebuild the live Job library test against the exact dependencies from the native Puzzle build."""

from functools import lru_cache
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import tomllib

root = Path.cwd()
framework = root / "🧰️framework"
generated = Path(__file__).resolve().parent / "🗑️generated"
retained = generated / "native-2d-dec02/b/debug/build"
output = generated / "job-receiving-check"
output.mkdir(exist_ok=True)
workspace = tomllib.loads((framework / "Cargo.toml").read_text())["workspace"]
owners = workspace["dependencies"]
fingerprints = {}
for record in retained.glob("*/*/fingerprint/lib-*.json"):
    marker = record.with_suffix("")
    if marker.is_file() and len(digest := marker.read_text().strip()) == 16:
        fingerprints[int.from_bytes(bytes.fromhex(digest), "little")] = record

@lru_cache(None)
def recorded(record):
    return json.loads(record.read_text())

def crate_name(record):
    return record.stem.removeprefix("lib-")

def old_library(record):
    owner = record.parent.parent
    files = [file for file in (owner / "out").glob(f"*{crate_name(record)}-{owner.name}.*")
             if file.suffix in {".rlib", ".so", ".dylib", ".dll"}]
    assert len(files) == 1, (record, files)
    return files[0]

def edges(record):
    return {name: fingerprints[digest] for _, name, _, digest in recorded(record)["deps"]
            if name != "build_script_build"}

@lru_cache(None)
def closure(record):
    return {record}.union(*(closure(child) for child in edges(record).values()))

def changed(record):
    return any(crate_name(member) in {"semio_framework_job_context", "semio_framework_job_context_step"}
               for member in closure(record))

job_records = [record for record in fingerprints.values()
               if crate_name(record) == "semio_framework_job_receiving" and "testkit" in json.loads(recorded(record)["features"])]
assert len(job_records) == 1, job_records
job = job_records[0]
graph = closure(job)
manifest = framework / owners["semio-framework-job-receiving"]["path"] / "Cargo.toml"
test_edges = edges(job)
choices = [record for record in graph if crate_name(record) == "serde_json"]
assert len(choices) == 1, choices
test_edges["serde_json"] = choices[0]

paths = [framework / "🔨️modules/🧵️job/🛬️receiving/🪙️budget/🦀️.rs"]
before = [sha256(path.read_bytes()).hexdigest() for path in paths]

def compile_source(record, dependencies, destination, test=False):
    name = crate_name(record)
    directory = framework / owners[name.replace("_", "-")]["path"]
    info = tomllib.loads((directory / "Cargo.toml").read_text())
    source = output / "budget-wrapper.rs"
    budget = framework / "🔨️modules/🧵️job/🛬️receiving/🪙️budget/🦀️.rs"
    source.write_text("use semio_framework_value_retained_clone::{ValueError,ValueRefusalKind,RetirementDemand,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};\n#[path=\""+os.path.relpath(budget, output).replace(os.sep, "/")+"\"] mod budget;\n")
    edition = info["package"]["edition"]
    if isinstance(edition, dict):
        edition = workspace["package"]["edition"]
    flags = ["--test"] if test else ["--crate-type=rlib"]
    features = json.loads(recorded(record)["features"])
    args = ["repo", "tools", "exec", "--light", "rustc", "--", str(source),
            "--crate-name", name, "--edition", edition,
            "--error-format=short", "--cap-lints=allow", "-C", "debuginfo=0", "-C", "link-arg=-Wl,--strip-debug",
            "-C", "metadata=puzzle_deadline_" + record.parts[-3], *flags, "-o", str(destination)]
    for feature in features:
        args += ["--cfg", f'feature="{feature}"']
    for alias, child in dependencies.items():
        library = rebuild(child)
        metadata = library.with_suffix(".rmeta")
        if metadata.is_file():
            args += ["--extern", f"{alias}={metadata}"]
        args += ["--extern", f"{alias}={library}"]
    dep_dirs = {old_library(item).parent for child in dependencies.values() for item in closure(child)}
    for dep_dir in sorted(dep_dirs | {output}):
        args += ["-L", f"dependency={dep_dir}"]
    environment = {**os.environ, "CARGO_MANIFEST_DIR": str(directory), "CARGO_PKG_NAME": info["package"]["name"],
                   "CARGO_PKG_VERSION": workspace["package"]["version"], "RUST_MIN_STACK": "134217728",
                   "CARGO_MANIFEST_PATH": str(directory / "Cargo.toml")}
    print("Compiling", name, "test" if test else "library", flush=True)
    if result := subprocess.run(args, env=environment).returncode:
        raise SystemExit(f"Rust compiler stopped for {name} with status {result}")

@lru_cache(None)
def rebuild(record):
    if True:
        return old_library(record)
    destination = output / f"lib{crate_name(record)}-{record.parts[-3]}.rlib"
    compile_source(record, edges(record), destination)
    return destination

test = output / ("job-tests.exe" if os.name == "nt" else "job-tests")
compile_source(job, test_edges, test, test=True)
assert before == [sha256(path.read_bytes()).hexdigest() for path in paths], "Job sources changed during the relink"
for path, digest in zip(paths, before):
    print(digest, path.relative_to(root), flush=True)
environment = {**os.environ, "RUST_MIN_STACK": "134217728", "CARGO_MANIFEST_DIR": str(manifest.parent)}
name = "budget::tests::exhausted_turn_returns_the_actual_remaining_grant_but_oversized_demand_is_refused"
listed = subprocess.check_output([test, name, "--list"], text=True, env=environment)
assert name + ": test" in listed, listed
raise SystemExit(subprocess.run([test, name, "--exact", "--test-threads=1", "--nocapture"], cwd=manifest.parent, env=environment).returncode)
