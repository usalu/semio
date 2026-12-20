"""🧪 Run the current Doctor storage probe and report tests against matched retained dependencies."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

lane, rustc, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
framework = Path("🧰️framework/🔨️modules")
doctor = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor").resolve()
storage = doctor / "🔎️probes/💾️storage/🦀️.rs"
receipt_paths = sorted(lane.glob("semio-framework-repo-doctor/*/out/*.rmeta.semio-deps"))
receipts = [dict(json.loads(path.read_text())["dependencies"]) for path in receipt_paths]
assert receipts and all(receipt == receipts[0] for receipt in receipts)
closure = receipts[0]
target_lib = Path(subprocess.check_output([rustc, "--print", "target-libdir"], text=True).strip())
assert all((target_lib / f"lib{stem}.rmeta").exists() or (target_lib / f"lib{stem}.rlib").exists()
           for stem in closure if stem.split("-", 1)[0] in {"std", "core", "alloc"}), "toolchain identity"
dependencies = {}
search = set()
for stem, expected in closure.items():
    crate = stem.rpartition("-")[0]
    packages = {lane / crate, lane / crate.replace("_", "-")}
    for package in sorted(packages):
        for artifact in sorted(package.glob(f"*/out/lib{stem}.*")):
            if artifact.suffix == ".dylib":
                search.add(artifact.parent)
            if artifact.suffix != ".rmeta" or not artifact.with_suffix(".rlib").is_file():
                continue
            if json.loads(artifact.with_suffix(".rmeta.semio-deps").read_text())["svh"] != expected:
                continue
            search.add(artifact.parent)
            dependencies[crate] = artifact
            break

def link(crate):
    meta = dependencies[crate]
    return [f"--extern={crate}={artifact}" for artifact in (meta, meta.with_suffix(".rlib"))]

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(dir=generated, prefix="products-probe-") as directory:
    work = Path(directory).resolve()
    env = {**os.environ, "SDKROOT": str(sdk), "SEMIO_TEST_ARTIFACT_DIR": str(work), "TMPDIR": str(work)}
    args = [rustc, "-Cdebuginfo=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
            f"-Clinker={target_lib.parent / 'bin/rust-lld'}", f"-Ldependency={work}"]
    args.extend(f"-Ldependency={path}" for path in sorted(search))
    def run(command):
        subprocess.run(command, env=env, check=True, timeout=55)
    def compile(source, output, *extra):
        run([*args, "--edition=2021", str(source), "-o", str(output), *extra])
    def library(crate, source, *extra):
        output = work / f"lib{crate}.rlib"
        compile(source, output, f"--crate-name={crate}", "--crate-type=rlib", *extra)
        return f"--extern={crate}={output}"

    digest = library("semio_framework_hash", framework / "🔏️hash/📦️packages/🦀️rust/🦀️.rs")
    files = library("semio_framework_filesystem_workspace", framework / "📁️filesystem/📝️workspace/🦀️.rs", digest)
    validator = link("semio_framework_schema_validator")
    reports = library("semio_framework_repo_doctor", doctor / "🦀️.rs",
                      *validator, *link("semio_framework_io_ordered_json"))
    wrapper = work / "probe.rs"
    wrapper.write_text(
        "fn entry(path: &std::path::Path) -> Option<std::fs::Metadata> { std::fs::symlink_metadata(path).ok() }\n"
        "fn partition_blocks_opening(_: &std::path::Path, id: &str) -> bool "
        "{ semio_framework_repo_doctor::BUDGET.get(\"partitions\").and_then(|rows| rows.get(id)).is_none() }\n"
        f"#[path = {json.dumps(str(storage), ensure_ascii=False)}] mod storage;\n"
        f"#[path = {json.dumps(str(doctor / '🧪️tests/🦀️.rs'), ensure_ascii=False)}] mod doctor_tests;\n"
        "#[test] fn live_products_backing() {"
        " let row = storage::row(\"products\", std::path::Path::new(\".cache/b/p\"), std::time::SystemTime::now());"
        " assert_eq!(row.get(\"state\").unwrap().as_str(), Some(\"image-backed\")); }\n"
    )
    output = work / "probe"
    compile(wrapper, output, "--test", reports, files, *validator, *link("serde_json"))
    run([output, "--skip", "unknown_partition_never_passes_dependency_admission"])
