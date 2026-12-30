"""🧪 Rebuild the live Context dependency graph and run its actual native-progress tests."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

root = Path.cwd()
ticket = Path(__file__).parent
build = Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD", "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
job_lane = os.environ.get("SEMIO_JOB_TESTKIT_FINGERPRINT", "ae8ec3ea08532c37")
job = build / "semio-framework-job" / job_lane / "fingerprint/lib-semio_framework_job.json"
index = {}
for fingerprint in build.glob("*/*/fingerprint/lib-*.json"):
    stamp = fingerprint.with_suffix("")
    if stamp.is_file():
        try:
            index[int.from_bytes(bytes.fromhex(stamp.read_text()), "little")] = fingerprint
        except ValueError:
            pass

graph = {}
order = []
def visit(fingerprint):
    if fingerprint in graph:
        return graph[fingerprint][2]
    metadata = json.loads(fingerprint.read_text())
    dependencies = []
    for _, alias, _, identity in metadata["deps"]:
        if alias == "build_script_build":
            continue
        dependency = index.get(identity)
        if dependency is None:
            raise RuntimeError(f"Missing pinned dependency {alias} ({identity}) for {fingerprint}")
        dependencies.append((alias, dependency))
    dirty = [visit(dependency) for _, dependency in dependencies]
    rebuild = "semio-framework-job-return-budget" in fingerprint.parts or ("--brep-source" in os.sys.argv[1:] and "semio-framework-pack-record-retained" in fingerprint.parts) or any(dirty)
    graph[fingerprint] = (metadata, dependencies, rebuild)
    if rebuild:
        order.append(fingerprint)
    return rebuild

visit(job)
if "--brep-source" in os.sys.argv[1:]:
    visit(build / "semio-framework-pack/ce856a6bb654c125/fingerprint/lib-pack.json")
print("rebuilding", len(order), "live crates", flush=True)
fingerprints_by_alias = {}
for fingerprint in graph:
    alias = fingerprint.name.removeprefix("lib-").removesuffix(".json")
    fingerprints_by_alias.setdefault(alias, []).append(fingerprint)
by_alias = {alias: variants[0] for alias, variants in fingerprints_by_alias.items() if len(variants) == 1}

def cached(fingerprint):
    alias = fingerprint.name.removeprefix("lib-").removesuffix(".json")
    lane = fingerprint.parent.parent
    candidates = [p for p in (lane / "out").glob(f"lib{alias}-{lane.name}.*") if p.suffix in {".rlib", ".dylib", ".so", ".dll"}]
    if len(candidates) != 1:
        raise RuntimeError(f"Missing cached artifact for {fingerprint}: {candidates}")
    return candidates[0]

def source(fingerprint):
    alias = fingerprint.name.removeprefix("lib-").removesuffix(".json")
    lane = fingerprint.parent.parent
    depfile = lane / "out" / f"{alias}-{lane.name}.d"
    first = depfile.read_text().splitlines()[0].split(": ", 1)[1].split(" ", 1)[0]
    marker = "/scratchpad/f/"
    if marker not in first:
        raise RuntimeError(f"Cannot map pinned source path: {first}")
    return root / first.split(marker, 1)[1]

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temp:
    out = Path(temp)
    deps = out / "deps"
    deps.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = deps / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    rebuilt = {}
    for fingerprint in order:
        metadata, dependencies, _ = graph[fingerprint]
        alias = fingerprint.name.removeprefix("lib-").removesuffix(".json")
        target = out / f"lib{alias}-{fingerprint.parent.parent.name}.rlib"
        command = ["rustc", "--edition=2021", "--crate-name", alias, "--crate-type=rlib", str(source(fingerprint)), "-L", f"dependency={deps}", "-L", f"dependency={out}", "-C", f"metadata=rebuild_{fingerprint.parent.parent.name}"]
        for feature in json.loads(metadata["features"]):
            command += ["--cfg", f'feature="{feature}"']
        for dep_alias, dependency in dependencies:
            artifact = rebuilt.get(dependency) or cached(dependency)
            command += ["--extern", f"{dep_alias}={artifact}"]
            if dependency not in rebuilt and artifact.with_suffix(".rmeta").is_file():
                command += ["--extern", f"{dep_alias}={artifact.with_suffix('.rmeta')}"]
        print("compile", alias, flush=True)
        subprocess.run([*command, "-o", str(target)], check=True)
        rebuilt[fingerprint] = target
    if "--brep-source" in os.sys.argv[1:]:
        import runpy
        runpy.run_path(str(ticket / "🐍️verify-brep-source-test.py"), init_globals=globals())
    elif "--brep" in os.sys.argv[1:]:
        import runpy
        runpy.run_path(str(ticket / "🐍️verify-live-brep-receiver.py"), init_globals=globals())
    else:
        test_source = root / "🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/🦀️.rs"
        command = ["rustc", "--edition=2021", "--test", "--crate-name", "native_progress_tests", str(test_source), "-L", f"dependency={deps}", "-L", f"dependency={out}"]
        for alias in ["semio_framework_job", "semio_framework_job_context", "semio_framework_job_context_step", "semio_framework_job_testing_caller", "semio_framework_job_payload", "semio_framework_value", "semio_framework_value_control_contract", "semio_framework_value_native_owned", "semio_framework_trace"]:
            fp = by_alias[alias]
            artifact = rebuilt.get(fp) or cached(fp)
            command += ["--extern", f"{alias}={artifact}"]
            if fp not in rebuilt and artifact.with_suffix(".rmeta").is_file():
                command += ["--extern", f"{alias}={artifact.with_suffix('.rmeta')}"]
        editor = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
        serde_id = next(row[3] for row in json.loads(editor.read_text())["deps"] if row[1] == "serde_json")
        artifact = cached(index[serde_id])
        command += ["--extern", f"serde_json={artifact}", "--extern", f"serde_json={artifact.with_suffix('.rmeta')}"]
        binary = out / "native-progress-tests"
        subprocess.run([*command, "-o", str(binary)], check=True)
        subprocess.run([str(binary), *os.sys.argv[1:]], check=True)
