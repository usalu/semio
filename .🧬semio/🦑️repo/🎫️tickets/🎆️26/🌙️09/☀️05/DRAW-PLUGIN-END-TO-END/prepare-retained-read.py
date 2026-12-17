from pathlib import Path
import json
import re
import sqlite3
import subprocess
import sys

root = Path("🧰️framework/🔨️modules/🖱️ui/🧠️runtime")
fixture_dir = root / "🧪️tests/🔬️cursor-unit"
paths = {
    "fault": root / "🧱️primitives/🚧️limits/🦀️.rs",
    "component": root / "⏭️cursor/🧩️component-advance-and-retirement/🦀️.rs",
    "step": root / "⏭️cursor/🚶️cursor-step/🦀️.rs",
    "test": fixture_dir / "🦀️.rs",
    "fixture": fixture_dir / "🔣️.json",
}
original = {key: path.read_text() for key, path in paths.items()}
updated = original.copy()

def replace(key, before, after):
    assert updated[key].count(before) == 1, (key, before)
    updated[key] = updated[key].replace(before, after)

replace("fault", "    DocumentSeal(ui_contract::UiDocumentAssemblyErrorKind),", """    DocumentSeal(ui_contract::UiDocumentAssemblyErrorKind),
    DocumentRead(ui_contract::UiDocumentLeaseError),
    DocumentReadRetirement(&'static str),
    ComponentComparison(&'static str),
    ComponentCopy(&'static str),""")
replace("component", "\n                        Err(_) => self.fail(SurfaceReconcileFault::AliasCapacity),", "\n                        Err(error) => self.fail(SurfaceReconcileFault::DocumentRead(error)),")
replace("component", """                let Some(ordinal) = current.ordinals.get(&diff.id).copied() else { return self.fail(SurfaceReconcileFault::AliasCapacity); };
                let progress = (|| {
                    let read = comparison.lease.as_ref().unwrap().try_read()?;
                    let old = read.exact_node(ordinal, diff.id)?;
                    comparison.cursor.advance(&old.component, &diff.record.component, work).map_err(|_| ui_contract::UiDocumentLeaseError::NodeIdentity)
                })();
                return match progress {
                    Ok(progress) => SurfaceReconcileStep::Yield { nodes: 0, bytes: progress.compared_bytes },
                    Err(ui_contract::UiDocumentLeaseError::Contended) => SurfaceReconcileStep::Yield { nodes: 0, bytes: 0 },
                    Err(_) => self.fail(SurfaceReconcileFault::AliasCapacity),
                };""", """                let Some(ordinal) = current.ordinals.get(&diff.id).copied() else { return self.fail(SurfaceReconcileFault::DocumentRead(ui_contract::UiDocumentLeaseError::NodeIdentity)); };
                let progress = (|| {
                    let read = match comparison.lease.as_ref().unwrap().try_read() {
                        Ok(read) => read,
                        Err(ui_contract::UiDocumentLeaseError::Contended) => return Ok(None),
                        Err(error) => return Err(SurfaceReconcileFault::DocumentRead(error)),
                    };
                    let old = read.exact_node(ordinal, diff.id).map_err(SurfaceReconcileFault::DocumentRead)?;
                    comparison.cursor.advance(&old.component, &diff.record.component, work).map(Some).map_err(SurfaceReconcileFault::ComponentComparison)
                })();
                return match progress {
                    Ok(Some(progress)) => SurfaceReconcileStep::Yield { nodes: 0, bytes: progress.compared_bytes },
                    Ok(None) => SurfaceReconcileStep::Yield { nodes: 0, bytes: 0 },
                    Err(fault) => self.fail(fault),
                };""")
replace("component", "\n                    Err(_) => self.fail(SurfaceReconcileFault::AliasCapacity),", "\n                    Err(reason) => self.fail(SurfaceReconcileFault::DocumentReadRetirement(reason)),")
replace("component", "return self.fail(SurfaceReconcileFault::AliasCapacity); }\n        };\n        if !self.usage.include(0, usize::from(progress.allocated_bytes != 0), progress.allocated_bytes)", "return self.fail(SurfaceReconcileFault::ComponentCopy(error.reason)); }\n        };\n        if !self.usage.include(0, usize::from(progress.allocated_bytes != 0), progress.allocated_bytes)")
updated["step"], count = re.subn(r"^                            _ => \{\n\s*self.record_diff = Some\(diff\);\n\s*self.fault = Some\(SurfaceReconcileFault::AliasCapacity\);\n\s*return SurfaceReconcileStep::Fault\(SurfaceReconcileFault::AliasCapacity\);\n                            \}", """                            failure => {
                                self.record_diff = Some(diff);
                                let error = failure.err().unwrap_or(ui_contract::UiDocumentLeaseError::NodeIdentity);
                                return self.fail(SurfaceReconcileFault::DocumentRead(error));
                            }""", updated["step"], flags=re.MULTILINE)
assert count == 1
replace("step", "Err(_) => { self.flat[index].child_ids = children; return self.fail(SurfaceReconcileFault::AliasCapacity); }", "Err(error) => { self.flat[index].child_ids = children; return self.fail(SurfaceReconcileFault::DocumentRead(error)); }")
replace("step", "Err(_) => return self.fail(SurfaceReconcileFault::AliasCapacity),", "Err(error) => return self.fail(SurfaceReconcileFault::DocumentRead(error)),")
replace("test", '#[test]\nfn abandoned_large_tree_cursor_leaves_the_retained_shadow_and_revision_unchanged() {', '''#[test]
fn wrong_record_ordinal_preserves_document_identity_failure() {
    let _guard = registry_guard();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let ordinal = fixture["read"]["ordinal"].as_u64().unwrap() as usize;
    let mut current = SurfaceShadow::from_text("s");
    current.reconcile(&tree(leaf("root"))).expect("baseline");
    let root = current.root.expect("baseline root");
    assert_eq!(current.ordinals.try_insert(root, ordinal).unwrap(), Some(0));
    let mut cursor = SurfaceReconcileCursor::new(tree(leaf("root")), &current);
    for _ in 0..4_096 {
        match cursor.step(&current) {
            SurfaceReconcileStep::Yield { .. } => {}
            SurfaceReconcileStep::Fault(SurfaceReconcileFault::DocumentRead(error)) => {
                assert_eq!(format!("{error:?}"), fixture["read"]["expected"].as_str().unwrap());
                return;
            }
            SurfaceReconcileStep::Fault(error) => panic!("unexpected document read fault: {error:?}"),
            SurfaceReconcileStep::Complete { .. } => panic!("invalid ordinal produced a retained shadow"),
        }
    }
    panic!("invalid ordinal did not terminate");
}
#[test]
fn abandoned_large_tree_cursor_leaves_the_retained_shadow_and_revision_unchanged() {''')
fixture = json.loads(original["fixture"])
assert fixture["schema"] == "semio.ui.reconcile-assembly-refusal.v1"
assert "read" not in fixture
fixture["read"] = {"records": [1], "ordinal": 7, "expected": "NodeIdentity"}
updated["fixture"] = json.dumps(fixture, separators=(",", ":")) + "\n"

with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE records (ordinal INTEGER PRIMARY KEY, id INTEGER NOT NULL)")
    records = list(enumerate(fixture["read"]["records"]))
    db.executemany("INSERT INTO records VALUES (?, ?)", records)
    assert db.execute("SELECT id FROM records WHERE ordinal = 0").fetchone() == (1,)
    assert db.execute("SELECT id FROM records WHERE ordinal = ?", (fixture["read"]["ordinal"],)).fetchone() is None

compiler = Path(sys.argv[1]).resolve()
for key, path in paths.items():
    if path.suffix == ".rs":
        subprocess.run([compiler, "--edition=2021", "-Zunpretty=ast-tree", "-"], input=updated[key], text=True, stdout=subprocess.DEVNULL, check=True)
for key, path in paths.items():
    assert path.read_text() == original[key], path
for key, path in paths.items():
    assert path.read_text() == original[key], path
    path.write_text(updated[key])
print("Four Rust ASTs and the independent SQLite missing-ordinal control passed.")
