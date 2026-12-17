import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

storage = Path(sys.argv[1]).resolve()
source = storage.parents[1]
archives = Path(sys.argv[2]).resolve()
rustc = Path(sys.argv[3]).resolve()
sdk = Path(sys.argv[4]).resolve()
artifacts = Path(__file__).parent / "🗑️generated"
framework = Path("🧰️framework/🔨️modules")
hash_source = framework / "🔏️hash/📦️packages/🦀️rust/🦀️.rs"
workspace_source = framework / "📁️filesystem/📝️workspace/🦀️.rs"
doctor, = archives.glob("semio-framework-repo-doctor/*/out")
suffix = doctor.parent.name
identity = doctor / ("libsemio_framework_repo_doctor-" + suffix + ".rmeta.semio-deps")
closure = dict(json.loads(identity.read_text())["dependencies"])
paths = sorted({str(p) for p in archives.glob("*/*/out") if p.is_dir()})
environment = dict(os.environ, SDKROOT=str(sdk))
linker = rustc.parent.parent / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
args = [str(rustc), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
for directory in paths:
    args.extend(("-L", "dependency=" + directory))
direct = []
for package in ("semio-framework-io-ordered-json", "semio-framework-schema-validator"):
    crate = package.replace("-", "_")
    expected = {value for stem, value in closure.items() if stem.rpartition("-")[0] == crate}
    assert len(expected) == 1, (crate, expected)
    selected = {}
    for meta in archives.glob(f"{package}/*/out/lib{crate}-*.rmeta"):
        sidecar = meta.with_suffix(".rmeta.semio-deps")
        archive = meta.with_suffix(".rlib")
        if sidecar.exists() and archive.exists() and json.loads(sidecar.read_text())["svh"] in expected:
            identity = meta.stat()
            selected[(identity.st_dev, identity.st_ino)] = meta
    assert len(selected) == 1, (crate, list(selected.values()))
    meta, = selected.values()
    direct.extend((f"--extern={crate}={meta}", f"--extern={crate}={meta.with_suffix('.rlib')}"))

def run(command, env):
    result = subprocess.run(command, env=env)
    if result.returncode:
        sys.exit(result.returncode)

with tempfile.TemporaryDirectory(prefix="doctor-probe-", dir=artifacts) as tmp:
    scratch = Path(tmp)
    filesystem = scratch / "libsemio_framework_filesystem_workspace.rlib"
    if len(sys.argv) == 5:
        digest = scratch / "libsemio_framework_hash.rlib"
        run([*args, "--crate-name", "semio_framework_hash", "--edition=2021", "--crate-type=rlib",
             str(hash_source), "-o", str(digest)], environment)
        run([*args, "--crate-name", "semio_framework_filesystem_workspace", "--edition=2021", "--crate-type=rlib",
             f"--extern=semio_framework_hash={digest}", str(workspace_source), "-o", str(filesystem)], environment)
    wrapper = scratch / "probe.rs"
    wrapper.write_text(
        "fn entry(path: &std::path::Path) -> Option<std::fs::Metadata> "
        "{ std::fs::symlink_metadata(path).ok() }\n"
        "#[path = " + json.dumps(str(storage / "🦀️.rs"), ensure_ascii=False) + "] mod storage;\n"
        "#[path = " + json.dumps(str(source / "🧪️tests/🦀️.rs"), ensure_ascii=False) + "] mod doctor_tests;\n",
        encoding="utf-8",
    )
    library = scratch / "libsemio_framework_repo_doctor.rlib"
    run([*args, "--crate-name", "semio_framework_repo_doctor", "--edition=2024", "--crate-type=rlib",
         "-Cmetadata=doctor_published_backing", *direct, str(source / "🦀️.rs"), "-o", str(library)], environment)
    if len(sys.argv) > 5:
        renderer = scratch / "render.rs"
        renderer.write_text(
            "use semio_framework_repo_doctor::{analysis, report, Json, Q};\n"
            "fn main() { let path = std::env::args().nth(1).unwrap();"
            "let fixture = Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap();"
            "for row in fixture.g(\"cases\").as_array() {"
            "let facts = row.g(\"facts\"); let result = analysis::analyze(facts);"
            "let built = analysis::build_report(facts, &result, row.g(\"repairs\").as_array());"
            "let en = Json::Arr(report::format_in(\"en\", &built).into_iter().map(Json::Str).collect());"
            "let both = Json::Arr(report::format(&built, &[\"en\", \"de\"]).into_iter().map(Json::Str).collect());"
            "println!(\"{}\", Json::obj().with(\"name\", row.g(\"name\").clone()).with(\"report\", Json::Str(built.pretty()))"
            ".with(\"en\", en).with(\"both\", both).compact()); } }",
            encoding="utf-8",
        )
        output = scratch / "render"
        run([*args, "--edition=2024", str(renderer), "-o", str(output),
             f"--extern=semio_framework_repo_doctor={library}"], environment)
        with Path(sys.argv[5]).open("x", encoding="utf-8") as rendered:
            result = subprocess.run([str(output), str(source / "🧪️tests/🧫️fixtures/🔣️.json")],
                                    env=environment, stdout=rendered)
        sys.exit(result.returncode)
    output = scratch / "probe"
    run([*args, "-L", f"dependency={scratch}", "--test", "--edition=2024", str(wrapper), "-o", str(output),
         f"--extern=semio_framework_filesystem_workspace={filesystem}",
         f"--extern=semio_framework_repo_doctor={library}"], environment)
    run([str(output), "--nocapture"], dict(environment, SEMIO_TEST_ARTIFACT_DIR=str(scratch)))
