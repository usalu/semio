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
    use WorksheetAddressOutputStatus as S;
    for (part, expected_path, namespace, index, hash, expected_revision, expected_bytes) in [CASES] {
        let snapshot = XlsxSnapshot { xml_parts: vec![Part { path: part.into() }] };
        let identity = WorksheetIdentityCursor { index, namespace, revision: Revision { hash } };
        let path = expected_path.as_bytes();
        let mut output = WorksheetAddressOutput::default();
        let mut total = 0;
        for _ in 0..path.len() + namespace.len() + 40 {
            let before = format!("{output:?}");
            assert_eq!(output.advance(&identity, &snapshot, path, 0, usize::MAX).unwrap(), (0, 0, S::NeedBudget(1)));
            assert_eq!(format!("{output:?}"), before);
            let retained = output.retained_bytes();
            match output.advance(&identity, &snapshot, path, 1, 0).unwrap() {
                (0, 0, S::NeedCapacity(capacity)) => {
                    assert_eq!(format!("{output:?}"), before);
                    let quoted = output.pending_capacity_bytes(capacity);
                    output.try_reserve_path(capacity).unwrap();
                    assert!(output.retained_bytes() >= retained + quoted);
                }
                (0, 0, S::NeedCopy(bytes)) => {
                    assert!(bytes > 0);
                    assert_eq!(output.advance(&identity, &snapshot, path, 1, bytes - 1).unwrap(), (0, 0, S::NeedCopy(bytes)));
                    assert_eq!(format!("{output:?}"), before);
                    let (work, copied, status) = output.advance(&identity, &snapshot, path, 1, bytes).unwrap();
                    assert_eq!((work, copied), (1, bytes));
                    assert_eq!(output.retained_bytes(), retained);
                    total += copied;
                    if status == S::Complete { break; }
                    assert_eq!(status, S::Progress);
                }
                (1, 0, S::Progress) => assert_eq!(output.retained_bytes(), retained),
                found => panic!("unexpected output {found:?}"),
            }
        }
        assert_eq!(output.advance(&identity, &snapshot, path, 0, 0).unwrap(), (0, 0, S::Complete));
        assert_eq!(total, expected_bytes + std::mem::size_of::<usize>());
        assert_eq!(output.finish(&identity, &snapshot, path).unwrap(), XlsxWorksheetAddress {
            part_path: expected_path.into(), node_path: vec![index], namespace_uri: namespace.into(),
            local_name: "sheetData".into(), revision: expected_revision.into(),
        });
        if let Ok(index) = usize::try_from(super::MAX_SAFE_INTEGER + 1) {
            let identity = WorksheetIdentityCursor { index, namespace, revision: Revision { hash } };
            let mut denied = WorksheetAddressOutput::default();
            denied.phase = 1;
            denied.try_reserve_path(1).unwrap();
            assert!(denied.advance(&identity, &snapshot, path, 1, usize::MAX).is_err());
            assert!(denied.node_path.is_empty());
        }
    }
}
'''.replace("CASES", "\n".join(cases))
with tempfile.TemporaryDirectory(prefix="wo-", dir=ticket / "🗑️generated") as temporary:
    work = Path(temporary)
    law_source = work / "law.rs"
    law_source.write_text(header + "\nmod worksheet_output {\n" + source + law + "\n}")
    binary = work / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-A", "dead_code", "--test", str(law_source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("One-work output matches independently encoded paths and UTF-8 byte counts.")
