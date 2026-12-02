"""🧪 Exercise the actual worksheet projection and snapshot guard against an independent XML fixture."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from xml.etree import ElementTree

ticket = Path(__file__).resolve().parent
path = next(Path("✏️s").glob("**/📕️xlsx/**/💡️inferences/🧭️cell-address/🧭️worksheet-identity/🦀️.rs"))
identity = path.read_text()
address = (path.parent.parent / "🦀️.rs").read_text()
fixture = json.loads((ticket / "xlsx-cache-cell-address-cases.json").read_text(encoding="utf-8"))
root = ElementTree.fromstring(fixture["xml"])
sheet_data, = [index for index, child in enumerate(root) if child.tag == f'{{{fixture["namespace"]}}}sheetData']
assert fixture["path"][0] == sheet_data

def segment(source, start, end):
    """🔬 Extract the normal production definition between unique structural markers."""
    a = source.index(start)
    return source[a:source.index(end, a)]

target = segment(identity, "pub struct WorksheetRevisionTarget", "/// 📍️ Caller-owned checkpoint")
project = segment(identity, "    pub(super) fn revision_target", "    fn workbook_root")
part = segment(identity, "    fn part_root", "    fn sheet_data_node")
bound = segment(address, "    pub fn revision_target", "    /// ⏭️ Advances under separate work")
guard = segment(address, "    fn check_snapshot", "    fn frames_required")
context = """
pub struct XmlNode(u8);
struct Document { root: Option<XmlNode> }
struct Part { document: Document }
pub struct XlsxSnapshot { xml_parts: Vec<Part> }
mod worksheet_identity {
    use super::*;
    TARGET
    pub struct WorksheetIdentityCursor { pub phase: u8, pub part: Option<usize>, pub sheet: Option<usize>, pub revision_started: bool }
    impl WorksheetIdentityCursor {
        pub fn worksheet_part_index(&self) -> Option<usize> { self.part }
        pub fn sheet_data_index(&self) -> Option<usize> { self.sheet }
        PROJECT
        PART
    }
}
use worksheet_identity::WorksheetIdentityCursor;
struct WorksheetAddressCursor { snapshot: Option<std::sync::Weak<XlsxSnapshot>>, closing: bool, identity: WorksheetIdentityCursor }
impl WorksheetAddressCursor { GUARD BOUND }
fn sample() -> std::sync::Arc<XlsxSnapshot> {
    std::sync::Arc::new(XlsxSnapshot { xml_parts: vec![Part { document: Document { root: Some(XmlNode(1)) } }, Part { document: Document { root: Some(XmlNode(2)) } }] })
}
fn main() {
    use std::sync::Arc;
    let source = sample();
    let foreign = sample();
    let mut address = WorksheetAddressCursor { snapshot: Some(Arc::downgrade(&source)), closing: false,
        identity: WorksheetIdentityCursor { phase: 13, part: Some(1), sheet: Some(SELECTED), revision_started: false } };
    assert!(matches!(address.revision_target(&foreign), Err("worksheet authority has a different snapshot")));
    assert!(address.revision_target(&source).unwrap().is_none());
    address.identity.phase = 14;
    let projected = address.revision_target(&source).unwrap().unwrap();
    assert_eq!((projected.part_index(), projected.path()), (1, [SELECTED]));
    assert!(std::ptr::eq(projected.root(), source.xml_parts[1].document.root.as_ref().unwrap()));
    assert_eq!(projected.root().0, 2);
    address.identity.revision_started = true;
    assert!(address.revision_target(&source).unwrap().is_none());
    address.identity.phase = 15;
    assert!(address.revision_target(&source).unwrap().is_none());
    address.closing = true;
    assert!(matches!(address.revision_target(&source), Err("worksheet address is closing")));
    address.snapshot = None;
    assert!(matches!(address.revision_target(&source), Err("worksheet address is not bound to a snapshot")));
}
"""
for marker, actual in (("TARGET", target), ("PROJECT", project), ("PART", part), ("GUARD", guard), ("BOUND", bound), ("SELECTED", str(sheet_data))):
    context = context.replace(marker, actual)
with tempfile.TemporaryDirectory(prefix="revision-target-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "law.rs"
    source.write_text(context, encoding="utf-8")
    binary = work / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2024", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual worksheet revision target preserves the independently selected coordinate and original source.")
