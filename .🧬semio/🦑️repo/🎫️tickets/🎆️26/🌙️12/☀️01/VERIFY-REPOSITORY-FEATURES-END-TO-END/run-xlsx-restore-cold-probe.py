"""🧪 Probe the XLSX cold restore path using the artifacts from the passed native lane."""

import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
repo = Path.cwd()
generated = ticket / "🗑️generated"
lane = repo / ".cache/b/r/m/u/l/p027da7/prototype/build"
mapping = json.loads((generated / "xlsx-sealed-closure.json").read_text())
assert mapping["mutation"]["shaMatches"]
ids = {
    "semio-s-artifact-stdio-xlsx-base": mapping["base"]["id"].rpartition("-")[2],
    "semio-s-artifact-stdio-xlsx-base-mutations": mapping["mutation"]["id"].rpartition("-")[2],
}
for ident, _ in mapping["base"]["selectedDependencies"]:
    if ident.startswith("semio_os_kernel-") or ident.startswith("semio_s_artifact_stdio_xlsx_base_model-"):
        name, _, digest = ident.rpartition("-")
        ids[name.replace("_", "-")] = digest
assert len(ids) == 4, ids
externs = {}
for package, ident in ids.items():
    name = package.replace("-", "_")
    matches = sorted(lane.glob(f"{package}/*/out/lib{name}-{ident}.rlib"))
    assert matches, (package, ident)
    externs[name] = matches[0]
folders = sorted({file.parent for file in lane.glob("*/*/out/lib*.rlib")})
folders.extend(file.parent for file in externs.values() if file.parent not in folders)
assert len(folders) < 1200, len(folders)
xlsx = next(repo.glob("✏️s/**/📕️xlsx"))
fixture = next(xlsx.glob("🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx"))
probe = generated / "xlsx-restore-cold-probe.rs"
exe = generated / "xlsx-restore-cold-probe"
fragment = (ticket / "xlsx-restore-ingress-input.rs").read_text().split("#[semio_framework_async_macros", 1)[0].splitlines()[2:]
probe.write_text(
    '''
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;

fn remove_cell_at(snapshot: &XlsxSnapshot, sheet: &str, row: u32, col: u32) -> XlsxMutation {
    let address = cell_address::xlsx_cell_address(snapshot, sheet, row, col).unwrap();
    XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row: false })
}
'''
    + "\n".join(fragment)
    + '''
fn main() {
    let workbook = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let base = decode_xlsx(&workbook).unwrap();
    let (forward, post, intact, omitted) = shared_restore_ingress_input(&base);
    let mut control = post.clone();
    assert!(apply_xlsx_mutation(&mut control, &intact).messages().is_empty());
    assert_eq!(control, base);
    assert!(apply_xlsx_mutation(&mut control, &forward).messages().is_empty());
    assert_eq!(control, post);
    let outcome = apply_xlsx_mutation(&mut control, &omitted);
    println!("intact_reversible=true omitted_messages={} omitted_changed={} omitted_equal_original={}",
        outcome.messages().len(), control != post, control == base);
}
''',
    encoding="utf-8",
)
arguments = [
    "rustc", "--edition=2024", "-C", "debuginfo=0", "-o", str(exe), str(probe),
    *(f"-Ldependency={directory.relative_to(repo)}" for directory in folders),
    *(f"--extern={name}={path.relative_to(repo)}" for name, path in externs.items()),
]
print(f"Linking against {len(folders)} sealed lane dependency directories", flush=True)
subprocess.run(arguments, check=True, timeout=60)
subprocess.run([str(exe), str(fixture)], check=True, timeout=15)
