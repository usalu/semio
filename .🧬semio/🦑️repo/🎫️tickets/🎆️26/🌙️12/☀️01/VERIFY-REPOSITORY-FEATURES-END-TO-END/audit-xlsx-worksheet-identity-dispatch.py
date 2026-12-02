"""🧪 Exercise paid worksheet dispatch with actual OPC target resolution."""
import json
from pathlib import Path
import posixpath
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
source = next(Path("✏️s").glob("**/📕️xlsx/**/🧭️worksheet-identity/🦀️.rs")).read_text()
start = source.index("    pub fn advance(")
end = source.index("    fn advance_dispatched(", start)
wrapper = source[start:end]
target = next(Path("✏️s").glob("**/🎒️zip/**/🧭️target/🦀️.rs")).read_text().split("#[cfg(test)]", 1)[0]
rows = json.loads((ticket / "worksheet-identity-dispatch-cases.json").read_text())
for owner, path, expected in rows:
    assert posixpath.normpath(posixpath.join(posixpath.dirname(owner), path)) == expected
fixtures = "\n".join("(" + ",".join(json.dumps(value,ensure_ascii=False) for value in row) + ")," for row in rows)
header = r'''
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorksheetIdentityStatus { Progress, NeedBudget(usize), NeedWorksheetBytes(usize), Complete }
struct XlsxSnapshot { owner: &'static [u8] }
struct RevisionTreeFrame;
struct WorksheetIdentityPaths<'a> { worksheet: &'a mut [u8] }
#[derive(Default)]
struct WorksheetIdentityCursor { phase: u8, dispatch_paid: bool, target: RelationshipTargetCursor, deep_work: usize }
impl WorksheetIdentityCursor {
'''
child = r'''
    fn advance_dispatched(&mut self, snapshot: &XlsxSnapshot, target: &str, paths: WorksheetIdentityPaths<'_>, _: &mut [RevisionTreeFrame], budget: usize)
        -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        use WorksheetIdentityStatus as S;
        if self.phase == 0 {
            let required = RelationshipTargetCursor::required_capacity(snapshot.owner, target);
            if paths.worksheet.len() < required { return Ok((0, S::NeedWorksheetBytes(required))); }
            let mut remaining = budget;
            if self.target.advance(snapshot.owner, target, paths.worksheet, &mut remaining) { self.phase = 1; }
            return Ok((budget - remaining, S::Progress));
        }
        if budget < self.deep_work { return Ok((0, S::NeedBudget(self.deep_work))); }
        self.phase = 19;
        Ok((self.deep_work, S::Complete))
    }
}
'''
law = r'''
#[test]
fn one_unit_resolves_neutral_targets_and_retains_storage_credit() {
    use WorksheetIdentityStatus as S;
    for (owner, target, expected) in [CASES] {
        let snapshot = XlsxSnapshot { owner: owner.as_bytes() };
        for grant in [1,2,7,64] {
            let mut cursor = WorksheetIdentityCursor { deep_work: 3, ..Default::default() };
            let mut worksheet = vec![];
            let mut calls = 0;
            let mut child_budget = grant;
            loop {
                calls += 1;
                assert!(calls < 1000);
                let before = cursor.dispatch_paid;
                assert_eq!(cursor.advance(&snapshot,target,WorksheetIdentityPaths{worksheet:&mut worksheet},&mut [],0).unwrap(), (0,S::NeedBudget(1)));
                assert_eq!(cursor.dispatch_paid,before);
                let (work,status) = cursor.advance(&snapshot,target,WorksheetIdentityPaths{worksheet:&mut worksheet},&mut [],child_budget).unwrap();
                assert!(work <= child_budget);
                match status {
                    S::NeedWorksheetBytes(bytes) => {
                        assert_eq!(work,0);
                        assert_eq!(cursor.dispatch_paid,before);
                        worksheet.resize(bytes,0);
                    }
                    S::NeedBudget(needed) => {
                        assert_eq!(work,0);
                        assert_eq!(needed,3+usize::from(!cursor.dispatch_paid));
                        child_budget = needed;
                    }
                    S::Progress => {}
                    S::Complete => break,
                }
            }
            assert!(!cursor.dispatch_paid);
            assert_eq!(&worksheet[cursor.target.result_range(worksheet.len()).unwrap()], expected.as_bytes());
            assert_eq!(cursor.advance(&snapshot,target,WorksheetIdentityPaths{worksheet:&mut worksheet},&mut [],1).unwrap(),(0,S::Complete));
        }
    }
}
'''.replace("CASES", fixtures)
rustc = shutil.which("rustc")
with tempfile.TemporaryDirectory(prefix="id-", dir=ticket / "🗑️generated") as temporary:
    work = Path(temporary)
    actual = work / "identity.rs"
    actual.write_text(source)
    import os
    subprocess.run([rustc, "--edition=2024", "-Zunpretty=ast-tree", str(actual)],
                   env={**os.environ,"RUSTC_BOOTSTRAP":"1"}, stdout=subprocess.DEVNULL, check=True)
    file = work / "law.rs"
    file.write_text(target + header + wrapper + child + law)
    binary = work / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc,"--edition=2024","--test",str(file),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("Actual OPC relationship targets and paid worksheet dispatch matched the neutral paths.")
