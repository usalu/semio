"""🔬 Link the current Rust graph projections and compare their output with Python."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path.cwd()
archive, producer, compiler, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:5])
mode = sys.argv[5] if len(sys.argv) > 5 else "--show"
assert mode in ("--show", "--scoped-inputs", "--fresh-graph-output", "--stage-check")
graph = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph"
stage = graph.parent / "🚉️land/🎭️stage-run/🔒️lock"
crate = "semio_framework_repo_stage_lock" if mode == "--stage-check" else "semio_framework_repo_library_build_graph"
fixture = graph / "🔍️projection/🧪️tests/🔣️.json"
target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
index = {}
decoder = json.JSONDecoder()
needle = '{"reason":"compiler-artifact"'
for line in producer.open(encoding="utf-8", errors="replace"):
    if needle in line:
        row, _ = decoder.raw_decode(line[line.index(needle):])
        for path in map(Path, row["filenames"]):
            if path.is_relative_to(archive) and path.suffix in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                index.setdefault(path.stem.removeprefix("lib"), {})[path.suffix] = path

def name(stem):
    return stem.rpartition("-")[0]

def one(rows, label="root"):
    rows = list(rows)
    if len(rows) != 1:
        raise ValueError(f"Exact archived compiler dependency required for {label}: {rows}")
    return rows[0]

def sidecar(path):
    return path.with_suffix(".rmeta.semio-deps")

root_meta = one(paths[".rmeta"] for stem, paths in index.items() if name(stem) == crate and ".rmeta" in paths)
receipt = json.loads(sidecar(root_meta).read_text())
by_identity = {}
for stem, paths in index.items():
    if ".rmeta" in paths and sidecar(paths[".rmeta"]).is_file():
        archived = json.loads(sidecar(paths[".rmeta"]).read_text())
        by_identity.setdefault((name(stem), archived["svh"]), []).append(paths)
    elif ".dylib" in paths or ".so" in paths:
        by_identity.setdefault((name(stem), None), []).append(paths)

closure = {}
for stem, svh in receipt["dependencies"]:
    if any((target_lib / f"lib{stem}{extension}").is_file() for extension in (".rmeta", ".rlib", ".dylib")):
        continue
    paths = one(by_identity.get((name(stem), svh)) or by_identity.get((name(stem), None), []))
    closure[stem] = {kind: path.resolve(strict=True) for kind, path in paths.items()}

def extern(label):
    paths = one((paths for stem, paths in closure.items() if name(stem) == label), label)
    return [f"--extern={label}={path}" for path in paths.values()]

linker = target_lib.parent / "bin/rust-lld"
environment = dict(os.environ, SDKROOT=str(sdk))
arguments = [str(compiler), "--edition=2021", "-Adead_code", "-Aunused_imports",
             "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
arguments += [f"-Ldependency={directory}" for directory in sorted({path.parent for paths in closure.values() for path in paths.values()})]
ticket = Path(__file__).parent
dependencies = ("semio_framework_repo_graph_generation_reader", "semio_framework_repo_task_model",
                "semio_framework_hash", "semio_framework_schema_validator", "serde", "serde_json")
if mode == "--stage-check":
    dependencies = ("semio_framework_physical_lock", "semio_framework_filesystem_workspace",
                    "semio_framework_hash", "semio_framework_toml_syntax", "serde", "serde_json")

with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="q") as scratch:
    work = Path(scratch)
    driver = work / "show.rs"
    if mode == "--stage-check":
        source = None
        driver = stage / "🦀️.rs"
    elif mode == "--scoped-inputs":
        source = "#[path = __PROJECTION__]\nmod projection;\n"
    elif mode == "--fresh-graph-output":
        entrypoint = graph.parents[2] / "⌨️cli/🧭️repo-cli/🏃️script-runtime/native_graph_output.rs"
        source = f"#[path = {json.dumps(str(entrypoint), ensure_ascii=False)}]\nmod output;\n"
    else:
        source = (ticket / "show-native-projection-driver.rs").read_text().replace(
            "__FIXTURE__", json.dumps(str(fixture), ensure_ascii=False)).replace(
            "__CATALOGUE__", json.dumps(str(graph / "🕰️generations/📖️documents/catalogue.rs"), ensure_ascii=False))
    if source is not None:
        driver.write_text(source.replace("__PROJECTION__", json.dumps(str(graph / "🔍️projection/🦀️.rs"), ensure_ascii=False)))
    program = work / "show"
    extra = ["--test"] if mode != "--show" else []
    if mode == "--stage-check":
        extra.append(f"--crate-name={crate}")
    if mode == "--fresh-graph-output":
        extra += [f"--extern={crate}={path.resolve(strict=True)}" for path in (root_meta, root_meta.with_suffix(".rlib"))]
    subprocess.run(arguments + extra +
                   [word for dependency in dependencies for word in extern(dependency)] +
                   [str(driver), "-o", str(program)], check=True, env=environment)
    if mode == "--stage-check":
        environment.update(SEMIO_STAGE_TEST_ROOT=str(work), SEMIO_STAGE_TEST_CARGO=str(compiler.with_name("cargo")),
                           SEMIO_TEST_ARTIFACT_DIR=str(work))
        subprocess.run([program, "--include-ignored", "--test-threads=1"], check=True, env=environment)
        sys.exit(0)
    if mode != "--show":
        filters = {"--scoped-inputs":"projection::assembly::task_inputs::tests::one_owner_inputs_match_full_projection_or_preserve_its_fallback",
                   "--fresh-graph-output":"output::tests::graph_output_is_terminal_on_the_shared_cases"}
        subprocess.run([program, "--exact", filters[mode]], check=True, env=environment)
        sys.exit(0)
    output = json.loads(subprocess.check_output([program], text=True, env=environment))

data = json.loads(fixture.read_bytes())
projects = data["graph"]["projects"]
project = data["project"]
utf16 = lambda value: value.encode("utf-16-be")
names = sorted(projects, key=utf16)
targets = sorted({target for record in projects.values() for target in record["targets"]}, key=utf16)
assert output == {"projects": names, "targets": targets, "project": projects[project], "withdrawn": True,
                  "unknown": True, "wrongFragment": True, "cancelled": True}
print(f"Current Rust and Python agree on {len(names)} projects, {len(targets)} targets, the complete {project} frame, and the negative project queries")
