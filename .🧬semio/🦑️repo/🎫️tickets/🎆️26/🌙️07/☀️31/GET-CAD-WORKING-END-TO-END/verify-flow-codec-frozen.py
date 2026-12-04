"""🧪️ Diagnose the authored Flow codec against one frozen native Cargo cohort."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

WORKSPACE = Path.cwd().resolve()
TICKET = Path(__file__).resolve().parent
BUILD = Path(os.environ.get("CAD_FROZEN_CARGO_BUILD", "/Users/ueli/t/cad-test-b")) / "debug/build"
FLOW = WORKSPACE / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow"
OWNER = FLOW / "🚪️io/💾️binary/🧬️mutations"
ENTRY = OWNER / "📦️packages/🦀️rust/🦀️.rs"
TEST = OWNER / "🧪️tests/🦀️.rs"
NAME = "semio_s_artifact_stdio_semio_flow_mutations"
LAW = "io::binary::mutations::persisted_wire_tests::prepared_flow_drag_binary_round_trips_through_original_receiver"
FINGERPRINT = BUILD / "semio-s-artifact-stdio-semio-flow-mutations/cef5eeb4e77d9d64/fingerprint" / f"lib-{NAME}.json"
UNIT = BUILD / "semio-s-artifact-flow-flow-unit-tests-2/b1484e237217515f/fingerprint/test-lib-semio_s_artifact_flow_flow_unit_tests_2.json"
OLD_DEPFILE = FINGERPRINT.parent.parent / "out" / f"{NAME}-cef5eeb4e77d9d64.d"
TOOLCHAIN = "nightly-2026-07-20"


def fail(message):
    raise SystemExit(message)


def marker(value):
    return value.to_bytes(8, "little").hex()


def index_markers():
    index = {}
    for path in BUILD.glob("*/*/fingerprint/*"):
        if path.name.endswith(".json") or not (path.name.startswith("lib-") or path.name == "run-build-script-build-script-build"):
            continue
        try:
            value = path.read_text().strip()
        except (OSError, UnicodeError):
            continue
        name = path.name[4:] if path.name.startswith("lib-") else "build_script_build"
        if re.fullmatch(r"[0-9a-f]{16}", value):
            index.setdefault((name, value), []).append(path)
            index.setdefault((None, value), []).append(path)
    return index


def unique(index, name, value):
    found = index.get((name, marker(value)), [])
    if not found and name != "build_script_build":
        found = [path for path in index.get((None, marker(value)), []) if path.name.startswith("lib-")]
    if len(found) != 1:
        fail(f"Frozen fingerprint is absent or ambiguous: {name} {marker(value)} ({len(found)})")
    return found[0]


def fingerprint(path):
    return json.loads(Path(str(path) + ".json").read_text())


def artifact(path, name):
    directory = path.parent.parent / "out"
    found = [p for p in directory.glob(f"lib{name}-*") if p.suffix in (".rlib", ".so", ".dylib", ".dll")]
    if len(found) != 1:
        fail(f"Frozen link artifact is absent or ambiguous: {name} in {directory}")
    return found[0]


def depfiles(path):
    line = path.read_text().splitlines()[0]
    paths = [Path(p).resolve() for p in shlex.split(line)[1:]]
    if not paths or any(not p.is_file() for p in paths):
        fail(f"Direct-source depfile is incomplete: {path}")
    return set(paths)


def sources():
    roots = [OWNER, FLOW / "🚪️io/📝️text/🧬️mutations", FLOW / "🧬️schema/🧬️mutations"]
    files = {p.resolve() for root in roots for p in root.rglob("*") if p.is_file() and p.suffix in (".rs", ".json", ".toml", ".semio")}
    files.update(depfiles(OLD_DEPFILE))
    files.update([TEST, TEST.with_name("🔣️.json"), WORKSPACE / "rust-toolchain.toml"])
    return {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--execute", action="store_true")
    parser.add_argument("--admitted", action="store_true")
    args = parser.parse_args()
    target, unit = json.loads(FINGERPRINT.read_text()), json.loads(UNIT.read_text())
    direct = {row[1]: row[3] for row in target["deps"]}
    unit_deps = {row[1]: row[3] for row in unit["deps"]}
    if len(direct) != 27 or direct["semio_os_kernel"] != unit_deps["semio_os_kernel"]:
        fail("The Flow direct dependencies or unit-test kernel no longer match the frozen cohort")
    direct["serde_json"] = unit_deps["serde_json"]
    index = index_markers()
    pending = list(direct.items())
    visited = {}
    while pending:
        name, value = pending.pop()
        key = (name, value)
        if key in visited:
            continue
        path = unique(index, name, value)
        visited[key] = path
        if name != "build_script_build":
            pending.extend((row[1], row[3]) for row in fingerprint(path)["deps"])
    artifacts = {artifact(path, path.name[4:]) for (name, _), path in visited.items() if name != "build_script_build"}
    direct_paths = {name: artifact(unique(index, name, value), name) for name, value in direct.items()}
    frozen_files = set(visited.values()) | {Path(str(path) + ".json") for path in visited.values()} | artifacts | {FINGERPRINT, UNIT}
    def frozen_state():
        return {str(path): (path.stat().st_size, path.stat().st_mtime_ns, path.stat().st_ino) for path in sorted(frozen_files)}
    frozen_before = frozen_state()
    kernel = fingerprint(unique(index, "semio_os_kernel", direct["semio_os_kernel"]))
    features = set(json.loads(kernel["features"]))
    if not {"protocol-laws", "mutation-testing"}.issubset(features):
        fail("Frozen kernel does not expose the requested test features")
    if any(fingerprint(p)["rustc"] != target["rustc"] for (name, _), p in visited.items() if name != "build_script_build"):
        fail("Frozen closure contains multiple compiler fingerprints")
    directories = sorted({str(p.parent.parent / "out") for (name, _), p in visited.items() if name != "build_script_build"})
    before = sources()
    print(f"Frozen cohort: {len(direct) - 1} direct libraries, pinned serde_json, {len(visited)} fingerprint nodes, {len(directories)} link directories")
    print(f"Kernel features: {sorted(features)}; compiler fingerprint: {target['rustc']}; toolchain requested: {TOOLCHAIN}")
    print(f"Direct live source and fixture hashes: {len(before)}; frozen link artifacts: {len(artifacts)}; authored exact law: {LAW}")
    print("Diagnostic only: transitive dependencies are historical, no managed artifacts or receipts are issued.")
    if not args.execute:
        print("Dry run only; no compiler or test executed.")
        return
    if not args.admitted:
        command = ["repo", "capacity", "run", "--lang=en", "--memory=3072", "--cpu=1", "--", "repo", "tools", "exec", "--light", "python", "--", str(Path(__file__).resolve()), "--execute", "--admitted"]
        raise SystemExit(subprocess.run(command, cwd=WORKSPACE).returncode)
    output = TICKET / "🗑️generated" / "flow-codec-frozen"
    output.mkdir(parents=True, exist_ok=True)
    wrapper = output / "codec-test.rs"
    wrapper.write_text(f'extern crate {NAME} as flow;\nextern crate semio_os_kernel as protocol;\npub use flow::schema;\nmod io {{ pub mod binary {{ pub mod mutations {{ #[path = {json.dumps(str(TEST), ensure_ascii=False)}] mod persisted_wire_tests; }} }} }}\n')
    library = output / f"lib{NAME}.rlib"
    executable = output / ("codec-test.exe" if os.name == "nt" else "codec-test")
    library_paths = [item for path in [str(output), *directories] for item in ("-L", "dependency=" + path)]
    externs = [item for name, path in direct_paths.items() if name != "serde_json" for item in ("--extern", f"{name}={path}")]
    rustc = ["repo", "tools", "exec", "--light", "rustup", "--", "run", TOOLCHAIN, "rustc"]
    def compile_args(label, values):
        path = output / (label + ".args")
        if any("\n" in str(value) for value in values):
            fail("A rustc argument contains a newline")
        path.write_text("\n".join(map(str, values)) + "\n")
        subprocess.run([*rustc, "@" + str(path)], cwd=WORKSPACE, env={**os.environ, "CARGO_MANIFEST_DIR": str(ENTRY.parent), "CARGO_PKG_NAME": "semio-s-artifact-stdio-semio-flow-mutations"}, check=True)
    common = ["--edition=2021", "-C", "debuginfo=0", "-Z", "threads=1", *library_paths]
    compile_args("library", [*common, "--crate-name", NAME, "--crate-type", "rlib", *externs, str(ENTRY), "-o", str(library), "--emit", f"link,dep-info={output / 'library.d'}"])
    if not depfiles(output / "library.d").issubset({Path(p) for p in before}):
        fail("Current compiler observed direct inputs missing from the precompile snapshot")
    compile_args("test", [*common, "--test", "--crate-name", "flow_codec_frozen", "--extern", f"{NAME}={library}", "--extern", f"semio_os_kernel={direct_paths['semio_os_kernel']}", "--extern", f"serde_json={direct_paths['serde_json']}", str(wrapper), "-o", str(executable)])
    if before != sources() or frozen_before != frozen_state():
        fail("Direct Flow inputs or frozen artifact metadata changed during compilation")
    result = subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-c", "import os,sys; os.execv(sys.argv[1],sys.argv[1:])", str(executable), LAW, "--exact", "--test-threads=1", "--nocapture"], cwd=WORKSPACE, text=True, capture_output=True)
    print(result.stdout, end="")
    print(result.stderr, end="", file=sys.stderr)
    if result.returncode or f"test {LAW} ... ok" not in result.stdout or not re.search(r"test result: ok\. 1 passed; 0 failed;", result.stdout) or before != sources() or frozen_before != frozen_state():
        fail("Exact Flow codec verdict or unchanged direct inputs not established")
    print("Diagnostic exact Flow codec law passed against the frozen dependency cohort.")


if __name__ == "__main__":
    main()
