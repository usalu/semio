from difflib import unified_diff
from pathlib import Path
import argparse
import json
import sqlite3
import subprocess

root = Path("🧰️framework/🔨️modules/🖱️ui/🧠️runtime")
fixture_dir = root / "🧪️tests/🔬️cursor-unit"
test_anchor = "//#region ⏭️ResumableCursor"
test = r'''#[test]
fn duplicate_assembly_record_preserves_refusal_and_retained_shadow() {
    let _guard = registry_guard();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let records = fixture["records"].as_array().unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0], records[1]);
    let current = SurfaceShadow::from_text("s");
    let before = current.snapshot();
    let mut cursor = SurfaceReconcileCursor::new(tree(container("root", vec![leaf("child")])), &current);
    let mut injected = false;
    for _ in 0..4_096 {
        if !injected && cursor.stage == SurfaceReconcileStage::DiffRecords {
            let first = cursor.postorder[0];
            let duplicate = cursor.postorder[1];
            cursor.ids[duplicate] = cursor.ids[first];
            injected = true;
        }
        match cursor.step(&current) {
            SurfaceReconcileStep::Yield { .. } => {}
            SurfaceReconcileStep::Fault(SurfaceReconcileFault::DocumentAssembly(kind)) => {
                assert!(injected);
                assert_eq!(format!("{kind:?}"), fixture["expected"].as_str().unwrap());
                assert_eq!(current.snapshot(), before);
                return;
            }
            outcome => panic!("unexpected duplicate record outcome: {}", match outcome {
                SurfaceReconcileStep::Fault(_) => "different fault",
                _ => "completed",
            }),
        }
    }
    panic!("duplicate record did not terminate");
}
'''
parser = argparse.ArgumentParser()
parser.add_argument("--apply", action="store_true")
parser.add_argument("--check-rust", type=Path)
args = parser.parse_args()
fixture = json.loads((fixture_dir / "🔣️.json").read_text())
with sqlite3.connect(":memory:") as connection:
    connection.execute("CREATE TABLE records (id INTEGER PRIMARY KEY)")
    try:
        connection.executemany("INSERT INTO records VALUES (?)", ((row,) for row in fixture["records"]))
    except sqlite3.IntegrityError as error:
        assert error.sqlite_errorname == "SQLITE_CONSTRAINT_PRIMARYKEY"
        assert fixture["expected"] == "DuplicateNode"
    else:
        raise AssertionError("independent oracle accepted duplicate record")
edits = {
    root / "🧱️primitives/🚧️limits/🦀️.rs": [
        ("    AliasCapacity,\n", "    AliasCapacity,\n    DocumentAssembly(ui_contract::UiDocumentAssemblyErrorKind),\n    DocumentSeal(ui_contract::UiDocumentAssemblyErrorKind),\n"),
    ],
    root / "⏭️cursor/🧩️component-advance-and-retirement/🦀️.rs": [
        ("Err(_) => return self.fail(SurfaceReconcileFault::AliasCapacity),", "Err(error) => return self.fail(SurfaceReconcileFault::DocumentAssembly(error.kind)),"),
        ("return self.fail(SurfaceReconcileFault::AliasCapacity); }\n        };\n        if !self.usage.include(0, usize::from(progress.allocated_bytes != 0), progress.allocated_bytes)", "return self.fail(SurfaceReconcileFault::DocumentAssembly(error.kind)); }\n        };\n        if !self.usage.include(0, usize::from(progress.allocated_bytes != 0), progress.allocated_bytes)"),
    ],
    root / "♻️reconcile/🏃️reconcile-job/🦀️.rs": [
        ("Err(_) => { state.fault = Some(SurfaceReconcileFault::AliasCapacity); state.phase = SurfaceReconcileJobPhase::Fault; SurfaceReconcileJobStep::Fault }", "Err(error) => { state.fault = Some(SurfaceReconcileFault::DocumentSeal(error.kind)); state.phase = SurfaceReconcileJobPhase::Fault; SurfaceReconcileJobStep::Fault }"),
    ],
    fixture_dir / "🦀️.rs": [(test_anchor, test_anchor + "\n" + test.rstrip())],
}
staged = {}
for path, changes in edits.items():
    original = path.read_text()
    updated = original
    for before, after in changes:
        start = updated.index("    pub(super) fn advance_record_assembly") if "component-advance-and-retirement" in str(path) else 0
        prefix, section = updated[:start], updated[start:]
        expected = 2 if before == "Err(_) => return self.fail(SurfaceReconcileFault::AliasCapacity)," else 1
        if after in section:
            raise RuntimeError(f"Change already present in {path}; inspect live bytes")
        assert section.count(before) == expected, path
        updated = prefix + section.replace(before, after)
    staged[path] = (original, updated)

if args.check_rust:
    compiler = args.check_rust.resolve()
    for path, (_, updated) in staged.items():
        subprocess.run([compiler, "--edition=2024", "-Zunpretty=ast-tree", "-"], input=updated, text=True, stdout=subprocess.DEVNULL, check=True)
        print("Rust syntax verified:", path)

if args.apply:
    for path, (original, _) in staged.items():
        assert path.read_text() == original, path
    for path, (original, updated) in staged.items():
        assert path.read_text() == original, path
        path.write_text(updated)
else:
    patch = "".join(
        "".join(unified_diff(original.splitlines(keepends=True), updated.splitlines(keepends=True), f"a/{path}", f"b/{path}"))
        for path, (original, updated) in staged.items()
    )
    Path(__file__).with_name("retained-assembly-diagnostic.patch").write_text(patch)
print("independent SQLite oracle passed; verified", len(staged), "current source anchors")
