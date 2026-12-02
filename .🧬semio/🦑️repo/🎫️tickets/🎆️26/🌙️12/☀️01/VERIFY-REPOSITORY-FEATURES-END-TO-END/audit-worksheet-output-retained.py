"""🧪 Exercise separately granted worksheet output against the current address implementation."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from urllib.parse import quote, unquote

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
path = next((repo / "✏️s").glob("**/📕️xlsx/**/🧭️worksheet-output/🦀️.rs"))
source = path.read_text().split("#[cfg(test)]", 1)[0].split("use super::", 1)[1]
source = "use super::" + source
stage = (ticket / "worksheet-output-retained-stage.rs").read_text().split("\n", 1)[1]
fixture = json.loads((ticket / "worksheet-output-retained-cases.json").read_text())["cases"]
cases = []
for case in fixture:
    canonical = "/" * case["slashes"] + case["part"]
    assert unquote(quote(canonical, safe="/")) == canonical
    total_copy = len(canonical.encode()) + len(case["namespace"].encode()) + len("sheetData") + 16
    cases.append("(" + ", ".join([
        json.dumps(case["part"],ensure_ascii=False), json.dumps(canonical,ensure_ascii=False),
        json.dumps(case["namespace"]), str(case["index"]), "0x"+case["hash"],
        json.dumps(case["hash"]), str(total_copy),
    ]) + "),")
header = '''
#[derive(Debug, PartialEq, Eq)]
pub struct XlsxWorksheetAddress { part_path: String, node_path: Vec<usize>, namespace_uri: String, local_name: String, revision: String }
pub struct Part { path: String }
pub struct XlsxSnapshot { xml_parts: Vec<Part> }
pub struct Revision { hash: u64 }
impl Revision { pub fn hash_value(&self) -> u64 { self.hash } }
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
pub mod worksheet_identity {
    use super::{Revision, XlsxSnapshot};
    pub struct WorksheetIdentityCursor { pub index: usize, pub namespace: &'static str, pub revision: Revision }
    impl WorksheetIdentityCursor {
        pub fn revision(&self) -> Option<&Revision> { Some(&self.revision) }
        pub fn worksheet_path<'a>(&self, bytes: &'a [u8]) -> Option<&'a [u8]> { Some(bytes) }
        pub fn worksheet_part_index(&self) -> Option<usize> { Some(0) }
        pub fn sheet_data_index(&self) -> Option<usize> { Some(self.index) }
        pub fn worksheet_namespace(&self, _: &XlsxSnapshot) -> Option<&str> { Some(self.namespace) }
    }
}
'''
law = r'''
#[test]
fn one_work_per_field_and_exact_physical_bytes() {
    use super::{Part, Revision};
    use WorksheetOutputFunding as F;
    for (part, expected_path, namespace, index, hash, expected_revision, expected_bytes) in [CASES] {
        let snapshot = XlsxSnapshot { xml_parts: vec![Part { path: part.into() }] };
        let identity = WorksheetIdentityCursor { index, namespace, revision: Revision { hash } };
        let path = expected_path.as_bytes();
        let mut output = WorksheetAddressOutput::default();
        let mut total = 0;
        for _ in 0..path.len() + namespace.len() + 40 {
            let demand = output.next_funding(&identity, &snapshot, path).unwrap();
            let before = format!("{output:?}");
            let zero = output.advance_funded(&identity, &snapshot, path, 0, usize::MAX).unwrap();
            assert_eq!((zero.work, zero.copied_bytes), (0,0));
            assert_eq!(format!("{output:?}"), before);
            let quota = match demand {
                F::Capacity(capacity) => {
                    let refused = output.advance_funded(&identity, &snapshot, path, 1, usize::MAX).unwrap();
                    assert_eq!((refused.work, refused.copied_bytes), (0,0));
                    assert_eq!(format!("{output:?}"), before);
                    let quoted = output.pending_capacity_bytes(capacity);
                    let retained = output.retained_bytes();
                    output.try_reserve_path(capacity).unwrap();
                    assert!(output.retained_bytes() >= retained + quoted);
                    continue;
                }
                F::Work => 0,
                F::Copy(bytes) => {
                    let refused = output.advance_funded(&identity, &snapshot, path, 1, bytes - 1).unwrap();
                    assert_eq!((refused.work, refused.copied_bytes), (0,0));
                    assert_eq!(format!("{output:?}"), before);
                    bytes
                }
                F::Complete => break,
            };
            let retained = output.retained_bytes();
            let applied = output.advance_funded(&identity, &snapshot, path, 1, quota).unwrap();
            assert_eq!((applied.work, applied.copied_bytes), (1, quota));
            assert_eq!(output.retained_bytes(), retained);
            total += quota;
        }
        assert_eq!(output.next_funding(&identity, &snapshot, path).unwrap(), F::Complete);
        assert_eq!(total, expected_bytes + std::mem::size_of::<usize>());
        let expected = XlsxWorksheetAddress {
            part_path: expected_path.into(), node_path: vec![index], namespace_uri: namespace.into(),
            local_name: "sheetData".into(), revision: expected_revision.into(),
        };
        assert_eq!(output.finish(&identity, &snapshot, path).unwrap(), expected);

        let mut narrow = WorksheetAddressOutput::default();
        let mut stalled = false;
        for _ in 0..path.len() + 10 {
            let (_, status) = narrow.advance(&identity, &snapshot, path, 1).unwrap();
            match status {
                WorksheetAddressOutputStatus::NeedCapacity(capacity) => narrow.try_reserve_path(capacity).unwrap(),
                WorksheetAddressOutputStatus::NeedBudget(bytes) if bytes > 1 => {
                    assert_eq!(narrow.advance(&identity, &snapshot, path, 1).unwrap(), (0, status));
                    stalled = true;
                    break;
                }
                _ => {}
            }
        }
        assert!(stalled);
        let mut cold = WorksheetAddressOutput::default();
        loop {
            let (_, status) = cold.advance(&identity, &snapshot, path, usize::MAX).unwrap();
            match status {
                WorksheetAddressOutputStatus::NeedCapacity(capacity) => cold.try_reserve_path(capacity).unwrap(),
                WorksheetAddressOutputStatus::Complete => break,
                _ => {}
            }
        }
        assert_eq!(cold.finish(&identity, &snapshot, path).unwrap(), expected);
        if let Ok(index) = usize::try_from(super::MAX_SAFE_INTEGER + 1) {
            let identity = WorksheetIdentityCursor { index, namespace, revision: Revision { hash } };
            let mut denied = WorksheetAddressOutput::default();
            denied.phase = 1;
            denied.try_reserve_path(1).unwrap();
            assert!(denied.advance_funded(&identity, &snapshot, path, 1, usize::MAX).is_err());
            assert!(denied.node_path.is_empty());
        }
    }
}
'''.replace("CASES", "\n".join(cases))
route_harness = r'''
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetAddressStatus { Progress, NeedOutputCapacity(usize), NeedBudget(usize), Complete }

struct PartCursor { phase: u8 }
struct WorksheetAddressCursor {
    closing: bool,
    complete: bool,
    identity_complete: bool,
    snapshot: Option<std::sync::Weak<XlsxSnapshot>>,
    duplicate: PartCursor,
    path_check: worksheet_output::CanonicalPartPathCursor,
    output: worksheet_output::WorksheetAddressOutput,
    identity: worksheet_identity::WorksheetIdentityCursor,
    worksheet: Vec<u8>,
}
impl WorksheetAddressCursor {
    fn check_snapshot(&self, snapshot: &XlsxSnapshot) -> Result<(), &'static str> {
        if self.snapshot.as_ref().is_some_and(|owner| !std::ptr::eq(owner.as_ptr(), snapshot)) {
            return Err("worksheet authority has a different snapshot");
        }
        Ok(())
    }
    fn advance(&mut self, snapshot: &XlsxSnapshot, _: &str, _: usize) -> Result<(usize, WorksheetAddressStatus), String> {
        self.check_snapshot(snapshot)?;
        if self.complete { return Ok((0, WorksheetAddressStatus::Complete)); }
        Err("cold discovery called after the fixture's sealed discovery".into())
    }
}
'''
route_law = r'''
#[test]
fn routed_output_waits_for_each_copy_quote_and_refuses_a_foreign_owner() {
    use WorksheetAddressFundedStatus::{Cursor, NeedCopy};
    use WorksheetAddressStatus as S;
    use std::sync::Arc;
    let path = "xl/😀.xml";
    let snapshot = Arc::new(XlsxSnapshot { xml_parts: vec![Part { path: path.into() }] });
    let foreign = Arc::new(XlsxSnapshot { xml_parts: vec![Part { path: path.into() }] });
    let mut cursor = WorksheetAddressCursor {
        closing: false, complete: false, identity_complete: true, snapshot: Some(Arc::downgrade(&snapshot)),
        duplicate: PartCursor { phase: 2 }, path_check: Default::default(), output: Default::default(),
        identity: worksheet_identity::WorksheetIdentityCursor { index: 4, namespace: "sml", revision: Revision { hash: 0x1234 } },
        worksheet: path.as_bytes().to_vec(),
    };
    assert_eq!(cursor.path_check.advance(path.as_bytes(), usize::MAX).1, Some(true));
    let mut saw_index = false;
    let mut saw_scalar = false;
    let mut finished = false;
    for _ in 0..100 {
        let before = format!("{:?}", cursor.output);
        assert!(cursor.advance_funded(&foreign, "Sheet", 1, usize::MAX).is_err());
        assert_eq!(format!("{:?}", cursor.output), before);
        match cursor.advance_funded(&snapshot, "Sheet", 1, 0).unwrap() {
            (0, 0, NeedCopy(bytes)) => {
                if bytes == 4 { saw_scalar = true; }
                if bytes == std::mem::size_of::<usize>() { saw_index = true; }
                assert_eq!(format!("{:?}", cursor.output), before);
                let (work, copied, status) = cursor.advance_funded(&snapshot, "Sheet", 1, bytes).unwrap();
                assert_eq!((work, copied), (1, bytes));
                if matches!(status, Cursor(S::Complete)) { finished = true; break; }
            }
            (0, 0, Cursor(S::NeedOutputCapacity(size))) => cursor.output.try_reserve_path(size).unwrap(),
            (1, 0, Cursor(S::Progress)) => {}
            _ => panic!("unexpected routed output transition"),
        }
    }
    assert!(finished && saw_index && saw_scalar);
    let address = cursor.output.finish(&cursor.identity, &snapshot, path.as_bytes()).unwrap();
    assert_eq!((address.part_path.as_str(), address.node_path.as_slice(), address.revision.as_str()), (path, &[4][..], "0000000000001234"));
}
'''
route = (ticket / "worksheet-output-funded-route.rs").read_text()
with tempfile.TemporaryDirectory(prefix="wo-", dir=ticket / "🗑️generated") as temporary:
    work = Path(temporary)
    law_source = work / "law.rs"
    law_source.write_text(header + "\nmod worksheet_output {\n" + source + stage + law + "\n}" + route_harness + route + route_law)
    binary = work / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-A", "dead_code", "--test", str(law_source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("One-work output matches live addresses and independent UTF-8 byte counts.")
