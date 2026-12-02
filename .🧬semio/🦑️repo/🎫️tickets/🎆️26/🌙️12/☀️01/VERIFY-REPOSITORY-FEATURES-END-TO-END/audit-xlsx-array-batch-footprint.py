"""🧪 Exercise incremental XLSX row admission with live Store footprint methods."""
from pathlib import Path
import json
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
store = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs").read_text()
schema = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations")
mutation_trait = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🦀️.rs").read_text()
point = re.findall(r"^    fn inverse_rows\(&self\) -> usize \{.*?^    }", mutation_trait, re.M | re.S)
assert len(point) == 1
rows = {}
for operation, location in (("Array", "🧮️create-array-formula"), ("Cache", "🧮️update-array-formula"), ("Cell", "✍️set-cell")):
    declared = json.loads((schema / location / "🧬️schema/🔣️.json").read_bytes()).get("x-semio-inverse-rows")
    rows[operation] = declared["bounded"] if declared else None
caps = re.findall(r"^pub const ARTIFACT_STORE_ONE_ITEM_MAXIMUM_(?:WORK_ITEMS|BYTES):.*?;$", store, re.M)
assert len(caps) == 2
start = store.index("pub struct ArtifactStoreOneItemFootprint")
end = store.index("/// 🎟️ One scheduler grant", start)
footprint = "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n" + store[start:end]
logic = (ticket / "xlsx-array-batch-footprint.rs").read_text().split("\n", 3)[3]
trait = """
pub trait Mutation<P> { POINT }
pub struct XlsxSnapshot;
pub enum XlsxMutation { Array, Cache, Cell }
impl Mutation<XlsxSnapshot> for XlsxMutation {
    fn inverse_rows(&self) -> usize { match self { BRANCHES } }
}
#[derive(Debug)]
pub enum VcsError { TooLarge { rows: usize, capacity: usize } }
fn point_inverse_rows<M: Mutation<XlsxSnapshot>>(value: &M) -> usize { value.inverse_rows() }
struct Ordinary;
impl Mutation<XlsxSnapshot> for Ordinary {}
""".replace("POINT", point[0]).replace("BRANCHES", ", ".join(
    f"Self::{kind} => {count if count is not None else 'point_inverse_rows(&Ordinary)'}" for kind, count in rows.items()
))
law = r"""
#[test]
fn incremental_rows_match_store_gesture_including_array_second_inverse() {
    let moves = [XlsxMutation::Array, XlsxMutation::Cache, XlsxMutation::Cell];
    let mut counter = ArrayBatchFootprint::default();
    for (index, operation) in moves.iter().enumerate() {
        counter.admit_next(operation, index + 1).unwrap();
        let wanted = ArtifactStoreOneItemFootprint::for_gesture::<XlsxSnapshot, XlsxMutation>(&moves[..=index]).unwrap();
        assert_eq!(counter.footprint().work_items, wanted.work_items);
        assert_eq!(counter.footprint().retained_bytes, index + 1);
    }
    assert_eq!(counter.footprint().work_items, 7);
}
#[test]
fn a_refused_item_leaves_the_previous_footprint() {
    let mut counter = ArrayBatchFootprint::default();
    counter.admit_next(&XlsxMutation::Array, 8).unwrap();
    let before = counter.footprint();
    assert!(counter.admit_next(&XlsxMutation::Cache, ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES + 1).is_err());
    assert_eq!(counter.footprint(), before);
    while counter.footprint().work_items + 2 <= ArrayBatchFootprint::MAXIMUM_WORK_ITEMS {
        counter.admit_next(&XlsxMutation::Cache, 8).unwrap();
    }
    let before = counter.footprint();
    let denial = counter.admit_next(&XlsxMutation::Cache, 8).unwrap_err();
    assert_eq!(denial.work_items, before.work_items + 2);
    assert_eq!(counter.footprint(), before);
}
"""
rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="array-footprint-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n".join([trait,*caps,footprint,logic,law]), encoding="utf-8")
    exe = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc,"--edition=2021","--test",str(source),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe),"--nocapture"],check=True,timeout=10)
