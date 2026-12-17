"""🧪 Run direct-script and existing selected-source laws against the exact release archives."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib

run_log = Path(sys.argv[1]).resolve(strict=True)
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)
source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/selected_source.rs").resolve(strict=True)
producer = "semio_framework_repo_graph_producer"
graph = "semio_framework_repo_library_build_graph"
needed = [producer, graph, "semio_framework_filesystem_workspace", "semio_framework_hash", "serde_json"]
toml = "semio_framework_toml_syntax"
frozen = next((Path(arg.split("=", 1)[1]).resolve(strict=True) for arg in sys.argv if arg.startswith("--local-producer=")), None)
archives = {}
with run_log.open() as stream:
    for line in stream:
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        row = json.loads(line)
        name = row["target"]["name"]
        if name in (producer, graph, toml) and not row["profile"]["test"]:
            archives[name] = next(Path(file) for file in row["filenames"] if file.endswith(".rlib"))
assert graph in archives and (producer in archives or frozen and toml in archives), (run_log, list(archives))
lane = archives[graph].parents[3]


def dependencies(path):
    result = subprocess.run([compiler, "-Zls=root", path.with_suffix(".rmeta")], capture_output=True, text=True, check=True)
    return dict(re.findall(r"^\d+ (\w+)-([a-f0-9]+) hash ", result.stdout + "\n" + result.stderr, re.MULTILINE))

reader_deps = dependencies(archives[graph])
producer_deps = dependencies(archives[producer]) if producer in archives else None
for crate in needed[2:]:
    if producer_deps:
        assert producer_deps[crate] == reader_deps[crate], (crate, producer_deps[crate], reader_deps[crate])
    archives[crate] = next(lane.glob(f"*/*/out/lib{crate}-{reader_deps[crate]}.rlib"))

def external(crate, path):
    return [f"--extern={crate}={artifact}" for artifact in (path, path.with_suffix(".rmeta"))]


current_law = r"""
#[test]
fn matches_the_held_current_graph_plan() {
    use semio_framework_repo_library_build_graph::{projection::current::{read_task_plan, TaskPlanScope}, public_catalogue, run_many_request::pinned_plan::Plan};
    use std::time::Instant;

    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    let backend = public_catalogue::storage_backend(&root, &|key| std::env::var(key).ok(), &|| false).unwrap();
    let task = "@semio-tech/repo-launcher-go:test";
    let request = Plan::parse(&["run", task, "--dry-run", "--exclude-dependencies"], None, &|| false).unwrap().unwrap();
    let started = Instant::now();
    let fresh = selected_source::plan(&root, &request, &|| false).unwrap();
    println!("Private fresh plan: {:?}", started.elapsed());
    let current = read_task_plan(&root, &root.join(".cache/b"), backend, &request, TaskPlanScope::Current,
        Instant::now() + public_catalogue::Query::duration(), &|| false, &|phase| eprintln!("{phase}")).unwrap();
    assert_eq!(fresh.trim_end(), current.document.trim_end());
}
"""

def heads():
    rows = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        facts = path.stat()
        rows[branch] = (facts.st_dev, facts.st_ino, facts.st_mtime_ns, hashlib.sha256(path.read_bytes()).hexdigest())
    return rows

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="go-direct-", dir=generated) as work:
        scratch = Path(work).resolve()
        harness = scratch / "law.rs"
        harness.write_text(f'#[path = "{source}"]\nmod selected_source;\n' + (current_law if "--compare-current" in sys.argv else ""))
        args = scratch / "rustc-args"
        executable = scratch / ("probe.exe" if os.name == "nt" else "probe")
        env = {**os.environ, "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        link = []
        if sdk := env.get("SEMIO_SCOPED_INPUTS_MACOS_SDK"):
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
            target = subprocess.run([compiler, "--print", "target-libdir"], capture_output=True, text=True, check=True)
            linker = Path(target.stdout.splitlines()[-1]).parent / "bin/rust-lld"
            link = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker)]
        search = [f"-Ldependency={folder}" for folder in sorted(lane.glob("*/*/out")) if folder.is_dir()]
        if producer not in archives:
            relative = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🦀️.rs"
            producer_source = frozen / relative
            manifest = producer_source.parent / "📦️packages/🦀️rust/Cargo.toml"
            env["CARGO_PKG_VERSION"] = tomllib.loads(manifest.read_text())["package"]["version"]
            words = ["--crate-type=rlib", "--emit=link,metadata", "--crate-name=" + producer,
                     "--edition=2021", "--out-dir", str(scratch), str(producer_source), *search]
            for crate in ("semio_framework_hash", toml, "serde_json"):
                words.extend(external(crate, archives[crate]))
            args.write_text("\n".join(words) + "\n", encoding="utf-8")
            subprocess.run([compiler, "@" + str(args)], check=True, env=env)
            archives[producer] = scratch / f"lib{producer}.rlib"
        words = ["--test", "--edition=2021", str(harness), "-o", str(executable), *link, *search]
        for crate in needed:
            words.extend(external(crate, archives[crate]))
        args.write_text("\n".join(words) + "\n", encoding="utf-8")
        subprocess.run([compiler, "@" + str(args)], check=True, env=env)
        before = heads()
        try:
            subprocess.run([executable, "--include-ignored", "--nocapture"], check=True, env=env)
        finally:
            assert heads() == before, "A public graph head moved"
        print("Both public graph heads retained identity, mtime and digest.")
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
