"""🧪 Run composition projection against current production Rust and neutral fixtures."""

import hashlib
import json
from pathlib import Path
import subprocess
import tomllib

TICKET = Path(__file__).resolve().parent
AREA = Path("🧰️framework/🔨️modules/🧬️schema/🧩️composition/📥️admission")
PACKAGE = AREA / "📦️packages/🦀️rust/Cargo.toml"
OUTPUT = TICKET / "🗑️generated/projection-native"
RUST = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc*"))
TYPES = """
use semio_framework_composition_admission::{ChildRestoreProjection, MeteredChildRestoreError};
use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor, ChildSlotSelection, ChildSlotSpec};

struct Parent;
impl ArtifactCompositionFields for Parent {
    fn child_slots() -> &'static [ChildSlotSpec] {
        &[ChildSlotSpec { name: "members", selection: ChildSlotSelection::ArtifactKind("s.test.member"), many: true }]
    }
    fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
        visitor.step()?;
        visitor.child("members", ChildRefFields { child_id: "child", artifact_id: "artifact", artifact_kind: "s.test.member", standard: "v1", subset: "all" })
    }
}
"""


def manifest(path):
    value = tomllib.loads(path.read_text(encoding="utf-8"))
    return value, (path.parent / value["lib"]["path"]).resolve()


def compile_library(package, externs=()):
    value, source = manifest(package)
    name = value["package"]["name"].replace("-", "_")
    output = OUTPUT / f"lib{name}.rlib"
    subprocess.run(
        [str(RUST), "--edition", value["package"]["edition"], "--crate-name", name, "--crate-type=rlib",
         str(source), *extern_flags(externs), "-o", str(output)],
        check=True,
    )
    return name, output


def extern_flags(libraries):
    return ["-L", f"dependency={OUTPUT}", *(flag for name, file in libraries for flag in ("--extern", f"{name}={file}"))]


def fixture_rows(rows, render):
    return ",\n".join(render(row) for row in rows["cases"])


def main():
    OUTPUT.mkdir(exist_ok=True)
    package, source = manifest(PACKAGE)
    packages = [(PACKAGE.parent / dep["path"] / "Cargo.toml").resolve() for dep in package["dependencies"].values()]
    dep_sources = [manifest(path)[1] for path in packages]
    schema_module = next(path for path in dep_sources if "#[path = " in path.read_text(encoding="utf-8"))
    schema_root = (schema_module.parent / "../../🦀️.rs").resolve()
    meter_path = AREA / "🧪️tests/🎟️meter-law.json"
    scoped_path = AREA / "🧪️tests/🧺️scoped-law.json"
    tracked = [PACKAGE, source, *packages, *dep_sources, schema_root, meter_path, scoped_path]
    hashes = {path: hashlib.sha256(path.read_bytes()).hexdigest() for path in tracked}
    libraries = [compile_library(path) for path in packages]
    production = compile_library(PACKAGE, libraries)
    meter = fixture_rows(json.loads(meter_path.read_bytes()), lambda row:
        f'({row["maxCharges"]}, "{row["copy"]}", {str(row["accepted"]).lower()})')
    scoped = fixture_rows(json.loads(scoped_path.read_bytes()), lambda row:
        f'({row["maxCharges"]}, {str(row["result"] == "ready").lower()}, {str(row["callback"]).lower()})')
    checks = """
#[test]
fn metered_projection_matches_neutral_copy_cases() {
    let parent = Parent;
    for (maximum, expected, accepted) in [METER] {
        let mut charged = 0;
        let mut copied = 0;
        let result = ChildRestoreProjection::from_snapshot_metered(&parent, &mut copied, |_| {
            if charged == maximum { return false; }
            charged += 1;
            true
        });
        let frame = std::mem::size_of::<ChildRestoreProjection<'_>>();
        let state = if copied == 0 { "zero" } else if copied < 2 * frame { "partial" } else { "complete" };
        assert_eq!(state, expected);
        assert_eq!(result.is_ok(), accepted);
        match result {
            Ok(projection) => {
                let plain = ChildRestoreProjection::from_snapshot(&parent).unwrap();
                assert_eq!(projection.get(0), plain.get(0));
                assert_eq!(projection.visit_steps(), plain.visit_steps());
            }
            Err(error) => assert_eq!(error, MeteredChildRestoreError::WorkDenied),
        }
    }
}

#[test]
fn scoped_projection_matches_neutral_lifetime_cases() {
    let parent = Parent;
    let mut recipient = ChildRestoreProjection::empty_recipient();
    let address = &recipient as *const _;
    for (maximum, ready, callback) in [SCOPED] {
        let mut charged = 0;
        let mut copied = 0;
        let mut called = false;
        let result = recipient.with_snapshot_scoped(&parent, &mut copied, |_| {
            if charged == maximum { return false; }
            charged += 1;
            true
        }, |projection| {
            called = true;
            assert_eq!(projection as *const _, address);
            assert_eq!(projection.get(0).unwrap().1.artifact_id, "artifact");
        });
        assert_eq!(result.is_ok(), ready);
        assert_eq!(called, callback);
        assert!(recipient.is_empty());
        assert_eq!(recipient.visit_steps(), 0);
        assert_eq!(copied == 0, maximum == 0);
    }
}
"""
    test = OUTPUT / "probe.rs"
    test.write_text(TYPES + checks.replace("METER", meter).replace("SCOPED", scoped), encoding="utf-8")
    executable = OUTPUT / ("probe.exe" if RUST.suffix == ".exe" else "probe")
    subprocess.run([str(RUST), "--edition=2021", "--test", str(test), *extern_flags([*libraries, production]), "-o", str(executable)], check=True)
    subprocess.run([str(executable), "--test-threads=1"], check=True)
    for path, digest in hashes.items():
        assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, f"source changed: {path}"
        print(digest, path)


if __name__ == "__main__":
    main()
