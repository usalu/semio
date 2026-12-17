"""🪆 Compile the exact Go inventory law against frozen release dependency archives."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

lane = Path(sys.argv[1]).resolve(strict=True)
compiler = Path(sys.argv[2]).resolve(strict=True)
sdk = Path(sys.argv[3]).resolve(strict=True) if len(sys.argv) > 3 else None
library = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library").resolve(strict=True)
units = library / "🏗️build/🧩️units"
go = units / "🐹️go/🦀️.rs"
policy = units / "🔣️.json"
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
marker = lane / ".semio-artifact.json"
retained = json.loads(marker.read_text()) if marker.is_file() else None
if retained:
    evidence = json.loads((lane.parent / "evidence.json").read_text())
    assert set(retained["files"]) == set(evidence["files"])
    receipt, = lane.glob("libsemio_framework_repo_installation-*.rmeta.semio-deps")
    assert receipt.name in evidence["files"]
    outputs = [lane]
else:
    planner = "semio_framework_repo_library_build_unit_planner"
    crate = planner.replace("_", "-")
    receipt, = (file for file in lane.glob(f"{crate}/*/out/lib*.rmeta.semio-deps")
                if file.name == f"lib{planner}-{file.parent.parent.name}.rmeta.semio-deps")
    outputs = [path for path in sorted(lane.glob("*/*/out")) if path.is_dir()]
metadata = json.loads(receipt.read_text())["dependencies"]
archive_names = {artifact.rsplit("-", 1)[0]: artifact for artifact, _ in metadata}
archive_paths = {path.name: path for directory in outputs for path in directory.iterdir()
                 if path.suffix in (".rlib", ".rmeta") and (not retained or path.name in evidence["files"])}

source = f"""
#[path = "{go}"]
mod go;
static POLICY: std::sync::LazyLock<serde_json::Value> =
    std::sync::LazyLock::new(|| serde_json::from_str(include_str!("{policy}")).unwrap());
const CANCELLED: i32 = 130;
fn unavailable() -> i32 {{ 75 }}
fn directory(path: &str) -> &str {{ path.rsplit_once('/').map_or("", |(dir, _)| dir) }}
"""
with tempfile.TemporaryDirectory(prefix="native-go-overlay-", dir=generated) as work:
    scratch = Path(work).resolve()
    src = scratch / "law.rs"
    args = scratch / "rustc-args"
    exe = scratch / ("law.exe" if os.name == "nt" else "law")
    src.write_text(source)
    env = {**os.environ, "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch),
           "TMP": str(scratch), "TEMP": str(scratch)}
    arguments = ["--test", "--edition=2021", "-Adead_code", str(src), "-o", str(exe)]
    for dependency in ("serde", "serde_json", "semio_framework_hash", "semio_framework_schema_validator"):
        for extension in (".rlib", ".rmeta"):
            archive = archive_paths["lib" + archive_names[dependency] + extension]
            arguments.append(f"--extern={dependency}={archive}")
    arguments.extend(f"-Ldependency={path}" for path in outputs)
    if sdk:
        env["SDKROOT"] = str(sdk)
        syslib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
        arguments += ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(syslib.parent / "bin/rust-lld")]
    args.write_text("\n".join(arguments) + "\n", encoding="utf-8")
    subprocess.run([compiler, "@" + str(args)], check=True, env=env)
    subprocess.run([exe, "native_go_inventory_maps_local_replacement_members", "the_bounded_go_suite_matches_the_canonical_fixture", "--nocapture"], check=True, env=env)
