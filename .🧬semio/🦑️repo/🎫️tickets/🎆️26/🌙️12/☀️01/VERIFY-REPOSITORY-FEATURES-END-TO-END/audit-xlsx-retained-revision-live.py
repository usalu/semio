"""🧪 Run the live pinned worksheet bridge in a separate Rust crate."""
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
stub = runpy.run_path(str(ticket / "audit-xlsx-revision-trait-owner.py"))["xml_shape"]
p = next(Path("✏️s").glob("**/📕️xlsx/**/💡️inferences/🧭️cell-address/🦀️.rs"))
worksheet = next(p.parent.glob("🧭*identity/*rs")).read_text()
address = p.read_text()
owner = next(Path("✏️s").glob("**/📕️xlsx/**/🗣️vocabulary/🧭️revision/🦀️.rs")).resolve()

def take(source, a, b):
    """🔬 Extract one production node by its surrounding structural markers."""
    start = source.index(a)
    return source[start:source.index(b, start)]

law = "use revision_owner::{RevisionHashStream, RevisionPollTurn, MaterializedRevisionView, poll_original_revision_seeded_guarded};\nuse semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;\nuse std::{future::Future, sync::{Arc, Mutex, Weak, atomic::{AtomicBool, AtomicUsize, Ordering}}, task::{Context, Poll, Waker}};\nstruct Document { root: Option<XmlNode> }\nstruct Part { document: Document }\npub struct XlsxSnapshot { xml_parts: Vec<Part> }\nmod worksheet_identity {\n    use super::*;\n    TARGET\n    pub struct WorksheetIdentityCursor {\n        pub phase: u8, pub part: Option<usize>, pub sheet: Option<usize>,\n        pub revision_started: bool, pub dispatch_paid: bool, pub hash: RevisionHashStream,\n    }\n    impl WorksheetIdentityCursor {\n        pub fn worksheet_part_index(&self) -> Option<usize> { self.part }\n        pub fn sheet_data_index(&self) -> Option<usize> { self.sheet }\n        PROJECTION\n        PART_ROOT\n    }\n}\nuse worksheet_identity::WorksheetIdentityCursor;\nstruct WorksheetAddressCursor { snapshot: Option<Weak<XlsxSnapshot>>, closing: bool, identity: WorksheetIdentityCursor }\nimpl WorksheetAddressCursor { GUARD METHOD }\nstruct OriginalRead { snapshot: Arc<XlsxSnapshot>, live: Arc<AtomicBool>, projected: Arc<AtomicUsize>, lease: u64 }\nfn current(read: &OriginalRead) -> bool { read.live.load(Ordering::SeqCst) }\nfn project(read: &OriginalRead) -> &XlsxSnapshot { read.projected.fetch_add(1, Ordering::SeqCst); read.snapshot.as_ref() }\nfn require_send<T: Send>(_: &T) {}\nfn main() {\n    for case in 0..5 {\n        let root = XmlNode::Element { name: \"worksheet\".into(), attrs: vec![], children: vec![\n            XmlNode::Comment { text: \"neighbour\".into() },\n            XmlNode::Element { name: \"sheetData\".into(), attrs: vec![], children: vec![XmlNode::Text { text: \"42\".into() }] },\n        ]};\n        let mut seed = RevisionHashStream::default();\n        seed.advance(b\"leading bytes\", usize::MAX);\n        let mut expected = seed;\n        expected.append_address_in(&MaterializedRevisionView::new(&root), &[1]).unwrap();\n        let original = Arc::new(XlsxSnapshot { xml_parts: vec![Part { document: Document { root: Some(root) } }] });\n        let owner = if case == 3 { Arc::new(XlsxSnapshot { xml_parts: vec![] }) } else { Arc::clone(&original) };\n        let live = Arc::new(AtomicBool::new(true));\n        let projected = Arc::new(AtomicUsize::new(0));\n        let read = OriginalRead { snapshot: Arc::clone(&original), live: Arc::clone(&live), projected: Arc::clone(&projected), lease: 761 };\n        let cursor = WorksheetAddressCursor { snapshot: Some(Arc::downgrade(&owner)), closing: false,\n            identity: WorksheetIdentityCursor { phase:14, part:Some(0), sheet:Some(1), revision_started:false, dispatch_paid:true, hash:seed } };\n        assert!(std::ptr::eq(cursor.identity.revision_target(&original).unwrap().unwrap().root(), original.xml_parts[0].document.root.as_ref().unwrap()));\n        let turns = Arc::new(Mutex::new(RevisionPollTurn::default()));\n        let cursor = Box::new(cursor);\n        let address = std::ptr::from_ref(cursor.as_ref());\n        let mut future = Box::pin(cursor.into_retained_revision(read, project, turns.as_ref(), current));\n        require_send(&future);\n        let mut cx = Context::from_waker(Waker::noop());\n        assert!(future.as_mut().poll(&mut cx).is_pending());\n        assert_eq!(projected.load(Ordering::SeqCst), 0);\n        turns.lock().unwrap().funded = true;\n        assert!(future.as_mut().poll(&mut cx).is_pending());\n        assert_eq!(projected.load(Ordering::SeqCst), 0);\n        assert!(turns.lock().unwrap().copy_required > 0);\n        let mut returned = None;\n        for i in 0..2_000 {\n            if i == 22 && case == 1 {\n                turns.lock().unwrap().cancel = true;\n                assert!(future.as_mut().poll(&mut cx).is_pending());\n                let receipt = turns.lock().unwrap();\n                assert_eq!((receipt.work, receipt.copied, receipt.released), (0, 0, 0));\n            }\n            let mut returning = turns.lock().unwrap().return_copy_bytes;\n            let quote = turns.lock().unwrap().copy_required.max(returning);\n            if quote > 0 {\n                let mut turn = turns.lock().unwrap();\n                turn.funded = true;\n                turn.copy_bytes = 0;\n                turn.capacity_bytes = usize::MAX;\n                turn.release_bytes = usize::MAX;\n                drop(turn);\n                assert!(future.as_mut().poll(&mut cx).is_pending());\n                assert_eq!(turns.lock().unwrap().copied, 0);\n            }\n            returning = turns.lock().unwrap().return_copy_bytes;\n            {\n                let mut turn = turns.lock().unwrap();\n                turn.funded = true;\n                turn.copy_bytes = usize::MAX;\n                turn.capacity_bytes = usize::MAX;\n                turn.release_bytes = usize::MAX;\n                if (i == 22 && case == 1) || (returning > 0 && case == 4) { turn.cancel = true; }\n            }\n            if i == 22 && case == 2 { live.store(false, Ordering::SeqCst); }\n            let step = future.as_mut().poll(&mut cx);\n            assert_eq!(Arc::strong_count(&turns), 1);\n            { let receipt = turns.lock().unwrap(); assert!(receipt.work == 0 || receipt.copied > 0); }\n            if let Poll::Ready(value) = step {\n                assert!(returning > 0);\n                let receipt = turns.lock().unwrap();\n                assert_eq!((receipt.work, receipt.copied, receipt.return_copy_bytes), (1, returning, 0));\n                returned = Some(value);\n                break;\n            }\n        }\n        let (cursor, source, result) = returned.expect(\"funded revision must return\");\n        assert_eq!(std::ptr::from_ref(cursor.as_ref()), address);\n        assert!(Arc::ptr_eq(&source.snapshot, &original));\n        assert_eq!(source.lease, 761);\n        assert_eq!(Arc::strong_count(&turns), 1);\n        drop(future);\n        if case == 0 {\n            assert_eq!(result, Ok(()));\n            assert_eq!((cursor.identity.hash, cursor.identity.phase, cursor.identity.dispatch_paid, cursor.closing), (expected, 15, false, false));\n        } else {\n            assert!(result.is_err() && cursor.closing);\n            assert_eq!((cursor.identity.phase, cursor.identity.hash), (14, seed));\n        }\n    }\n}\n"
law = law.replace("pub struct WorksheetIdentityCursor {", """struct SharedEntry(Option<(usize, usize)>);
    impl SharedEntry { fn untouched_entry(&self) -> Option<(usize, usize)> { self.0 } }
    pub struct WorksheetIdentityCursor {
        pub(super) shared_entry: SharedEntry,""")
law = law.replace("    pub struct WorksheetIdentityCursor {", "    pub(super) struct WorksheetIdentityCursor {", 1)
law = law.replace("mod worksheet_identity {\n    use super::*;", "mod worksheet_identity {\n    use super::*;")
law = law.replace("struct SharedEntry(", "pub(super) struct SharedEntry(pub(super) ")
law = law.replace("    for case in 0..5 {", "    for sample in 0..10 {\n        let shared = sample >= 5;\n        let case = sample % 5;")
law = law.replace(
    "        expected.append_address_in(&MaterializedRevisionView::new(&root), &[1]).unwrap();",
    """        if shared {
            let XmlNode::Element { children, .. } = &root else { unreachable!() };
            expected.append_address_in(&MaterializedRevisionView::new(&children[1]), &[]).unwrap();
        } else {
            expected.append_address_in(&MaterializedRevisionView::new(&root), &[1]).unwrap();
        }""",
)
law = law.replace(
    "WorksheetIdentityCursor { phase:14, part:Some(0), sheet:Some(1), revision_started:false, dispatch_paid:true, hash:seed }",
    "WorksheetIdentityCursor { phase:if shared {17} else {14}, part:Some(0), sheet:Some(1), revision_started:false, dispatch_paid:true, hash:seed, shared_entry:worksheet_identity::SharedEntry(shared.then_some((0,1))) }",
)
law = law.replace(
    "        assert!(std::ptr::eq(cursor.identity.revision_target(&original).unwrap().unwrap().root(), original.xml_parts[0].document.root.as_ref().unwrap()));",
    "        assert!(cursor.identity.retained_revision_selection(&original).unwrap().is_some());",
)
law = law.replace("(expected, 15, false, false)", "(expected, if shared {19} else {15}, false, false)")
law = law.replace("(14, seed)", "(if shared {17} else {14}, seed)")

for marker, actual in (
    ("TARGET", take(worksheet, "pub struct WorksheetRevisionTarget", "/// 📍️ Caller-owned checkpoint")),
    ("PROJECTION", take(worksheet, "    pub(super) fn revision_target", "    fn workbook_root")),
    ("PART_ROOT", take(worksheet, "    fn part_root", "    fn sheet_data_node")),
    ("GUARD", take(address, "    fn check_snapshot", "    fn frames_required")),
    ("METHOD", take(address, "    pub async fn into_retained_revision", "    /// ⏭️ Advances under separate work")),
):
    law = law.replace(marker, actual)
with tempfile.TemporaryDirectory(prefix="live-revision-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "xml.rs"
    source.write_text(stub, encoding="utf-8")
    main = work / "law.rs"
    main.write_text(law, encoding="utf-8")
    xml = work / "libsemio_s_artifact_stdio_xml.rlib"
    revision = work / "librevision_owner.rlib"
    binary = work / ("law.exe" if sys.platform == "win32" else "law")
    rustc = shutil.which("rustc")
    subprocess.run([rustc, "--edition=2024", "--crate-type=rlib", "--crate-name=semio_s_artifact_stdio_xml", str(source), "-o", str(xml)], check=True)
    subprocess.run([rustc, "--edition=2024", "--crate-type=rlib", "--crate-name=revision_owner", str(owner), "--extern", f"semio_s_artifact_stdio_xml={xml}", "-o", str(revision)], check=True)
    subprocess.run([rustc, "--edition=2024", str(main), "--extern", f"revision_owner={revision}", "--extern", f"semio_s_artifact_stdio_xml={xml}", "-L", str(work), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Live worksheet and shared-entry bridges passed paid continuation, cancellation, stale source and foreign source.")
