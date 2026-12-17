"""🧪 Run the declared-source Rust laws using the exact workspace sources and cached release dependencies."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import sqlite3
import re
import subprocess
import sys
import tempfile
from contextlib import nullcontext
import shutil

modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve()
graph = modules / "📚️library/🏗️build/🕸️graph"
source = modules / "⌨️cli/🧭️repo-cli/🏃️script-runtime/selected_source.rs"
lane = Path(sys.argv[1]).resolve()
builds = ["semio_framework_repo_graph_registry", "semio_framework_repo_graph_generation_reader", "semio_framework_repo_library_build_graph"]
sources = [
    graph / "🚪️admission/📇️registry/🦀️.rs",
    graph / "🕰️generations/📖️documents/🦀️.rs",
    graph / "🦀️rust/🦀️.rs",
]
producer = "semio_framework_repo_graph_producer"
rustc = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc"]
live = "--live" in sys.argv[2:]
owner = "@leutwiler/realparts-of-powers-z-n"
modes = ("prototype", "release")
rust_law = r"""
#[test]
fn live() {
    use semio_framework_repo_library_build_graph::{projection::current::HeadError, run_many_request::pinned_plan::Plan};
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    for mode in ["prototype", "release"] {
        let task = format!("@leutwiler/realparts-of-powers-z-n:build:{mode}");
        let args = ["run", &task, "--dry-run", "--exclude-dependencies"];
        let request = Plan::parse_current(&args, None, &|| false).unwrap().unwrap();
        let dry_run = selected_source::plan(&root, &request, &|| false).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&dry_run).unwrap();
        println!("LIVE_PLAN:{mode}:{parsed}");
        let closure = Plan::parse_current(&args[..3], None, &|| false).unwrap().unwrap();
        assert_eq!(selected_source::plan(&root, &closure, &|| false), Err(HeadError::Unsupported));
    }
}
"""

def read_heads():
    rows = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        if path.is_file():
            observed = path.stat()
            rows[branch] = [observed.st_dev, observed.st_ino, observed.st_mtime_ns,
                hashlib.sha256(path.read_bytes()).hexdigest()]
    if not rows:
        raise SystemExit("No public graph head was present to verify")
    return rows

def compare_live(native_output, planner_outputs, baseline):
    original_heads = read_heads()
    native = {mode: json.loads(text) for mode, text in re.findall(r"^LIVE_PLAN:([^:]+):(.+)$", native_output, re.MULTILINE)}
    assert set(native) == set(modes) and "2 passed; 0 failed" in native_output
    native_heads = re.search(r"^LIVE_HEADS:(.+)$", native_output, re.MULTILINE)
    if native_heads:
        assert json.loads(native_heads.group(1)) == original_heads
    else:
        snapshot = baseline.read_text()
        expected = dict(re.findall(r"^\.cache/b/g/(native|m)/generations/current\.json ([a-f0-9]{64}) ", snapshot, re.MULTILINE))
        at = datetime.strptime(baseline.parent.name.split("-")[0], "%Y%m%dT%H%M%S%fZ").replace(tzinfo=timezone.utc)
        assert expected == {branch: row[3] for branch, row in original_heads.items()}
        assert all(row[2] <= int(at.timestamp() * 1_000_000_000) for row in original_heads.values())
    registry = json.loads(Path("📋️build-owners.json").read_text())
    source = next(row["manifest"] for row in registry["owners"] if row["name"] == owner)
    declaration = Path(source).read_text()
    with sqlite3.connect(":memory:") as db:
        for mode, reference in zip(modes, planner_outputs, strict=True):
            task = f"{owner}:build:{mode}"
            start = re.search(r"(?m)^\{$", reference).start()
            old, _ = json.JSONDecoder().raw_decode(reference[start:])
            assert native[mode] == old, (mode, native[mode], old)
            rows = db.execute("SELECT json_extract(?1, '$.name') || ':' || key || ':' || ?2 FROM json_each(?1, '$.targets') WHERE key = 'build' AND json_extract(value, '$.executor') = 'repo:noop'",
                (declaration, mode)).fetchall()
            assert [row[0] for row in rows] == list(native[mode]["tasks"]["tasks"]) == native[mode]["tasks"]["roots"] == [task]
            assert native[mode]["tasks"]["dependencies"] == {task: []}
    assert original_heads == read_heads(), "A public graph head moved"
    print("Both complete direct plans agree with Semio and SQLite; public head bytes and metadata stayed unchanged.")
    for branch, (_, _, _, digest) in original_heads.items():
        print(f"{branch} public head SHA-256: {digest}")

if sys.argv[1] == "--compare":
    outputs = [Path(path).read_text() for path in sys.argv[2:5]]
    compare_live(outputs[0], outputs[1:], Path(sys.argv[5]) if len(sys.argv) > 5 else None)
    raise SystemExit(0)

def metadata(archive):
    result = subprocess.run(rustc + ["-Zls=root", str(archive.with_suffix(".rmeta"))], capture_output=True, text=True, check=True)
    return dict(re.findall(r"^\d+ ((?:\w|_)+)-([a-f0-9]+) hash ", result.stdout + "\n" + result.stderr, re.MULTILINE))

def externs(crate, path):
    return [f"--extern={crate}={artifact}" for artifact in (path, path.with_suffix(".rmeta")) if artifact.is_file()]

archives = {}
directories = sorted(lane.glob("*/*/out"))
for folder in directories:
    for artifact in folder.glob("lib*.rlib"):
        crate, suffix = artifact.stem.removeprefix("lib").rsplit("-", 1)
        archives.setdefault(crate, {})[suffix] = artifact

def exact(crate):
    return next(iter(archives[crate].values()))

def run_rustc(flags, scratch):
    args = scratch / "rustc-args"
    args.write_text("\n".join(flags + ["-Ldependency=" + str(folder) for folder in directories] + ["-Ldependency=" + str(scratch)]) + "\n", encoding="utf-8")
    result = subprocess.run(rustc + ["@" + str(args)], capture_output=True, text=True,
        env={**os.environ, "CARGO_PKG_VERSION": "0.1.0", "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)})
    if result.returncode:
        print(result.stdout, result.stderr, file=sys.stderr)
        raise SystemExit(result.returncode)

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
resume = next((Path(arg).resolve() for arg in sys.argv[2:] if arg != "--live"), None)
if resume and (resume.parent != generated.resolve() or not resume.name.startswith("decl-")):
    raise SystemExit("Resume must stay in the probe's generated scratch")
try:
    with (nullcontext(resume) if resume else tempfile.TemporaryDirectory(prefix="decl-", dir=generated)) as resource:
        scratch = Path(resource)
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        built = {}
        for crate, path in zip(builds + [producer], sources + [graph / "🏭️native-producer/🦀️.rs"], strict=True):
            output = scratch / f"lib{crate}.rlib"
            if resume and crate != producer and output.is_file() and output.with_suffix(".rmeta").is_file():
                built[crate] = output
                continue
            reference = metadata(exact(crate if crate != producer else builds[-1]))
            needed = []
            for name, suffix in reference.items():
                artifact = built.get(name) or archives.get(name, {}).get(suffix)
                if artifact:
                    needed.extend(externs(name, artifact))
            if crate == producer:
                needed.extend(externs("semio_framework_toml_syntax", exact("semio_framework_toml_syntax")))
            run_rustc(["--edition=2021", "--crate-name=" + crate, "--crate-type=rlib", "--emit=link,metadata",
                       "--out-dir", str(scratch), str(path), *needed], scratch)
            built[crate] = output
        harness = scratch / "lib.rs"
        harness.write_text(f'#[path = "{source.as_posix()}"]\nmod selected_source;\n' + (rust_law if live else ""), encoding="utf-8")
        deps = metadata(exact(builds[-1]))
        names = [builds[-1], producer, "serde_json", "semio_framework_filesystem_workspace", "semio_framework_hash"]
        required = [flag for crate in names for flag in externs(crate, built.get(crate) or archives[crate][deps[crate]])]
        run_rustc(["--test", "--edition=2021", "--crate-name=declared_overlay_probe", "-o", str(exe), str(harness), *required], scratch)
        env = {**os.environ, "TMPDIR": str(scratch.resolve()), "TMP": str(scratch.resolve()), "TEMP": str(scratch.resolve())}
        original_heads = read_heads() if live else None
        flags = ["--nocapture"] if live else ["--exact", "selected_source::tests::declared_source_overlay_observes_only_its_literal_plan_scope"]
        result = subprocess.run(["repo", "capacity", "run", "--memory=64", "--", str(exe), *flags],
            check=False, env=env, capture_output=live, text=True)
        if live:
            print(result.stdout, flush=True)
            print(result.stderr, file=sys.stderr)
            assert original_heads == read_heads(), "A public graph head moved"
            print("LIVE_HEADS:" + json.dumps(original_heads, separators=(",", ":"), sort_keys=True))
        raise SystemExit(result.returncode)
finally:
    if resume:
        shutil.rmtree(resume, ignore_errors=True)
    try:
        generated.rmdir()
    except OSError:
        pass
