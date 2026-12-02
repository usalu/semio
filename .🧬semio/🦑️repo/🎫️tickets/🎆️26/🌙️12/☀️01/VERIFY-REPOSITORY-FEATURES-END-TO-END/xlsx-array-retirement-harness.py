"""🧪 Exercise staged cursor retirement accessors with the live range parser."""
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).parent
cursor = (root / "xlsx-array-field-cursor.rs").read_text()
anchor = "    /// 🛑 Seals the cursor; the enclosing retained owner funds the state transition."
addition = """    pub fn retained_formula_capacity(&self) -> usize { self.formula.as_ref().map_or(0, String::capacity) }
    pub fn retains_formula(&self) -> bool { self.formula.is_some() }
    pub fn retirement_transfer_demand() -> Grant { header(2 * size_of::<Option<String>>()) }
    pub fn take_retirement_formula(&mut self, output: &mut Option<String>, grant: Grant) -> bool {
        if self.phase != Phase::Closing || self.formula.is_none() || output.is_some() || !allows(grant, Self::retirement_transfer_demand()) { return false; }
        *output = self.formula.take(); true
    }
    pub fn retirement_is_empty(&self) -> bool { self.formula.is_none() }
"""
assert cursor.count(anchor) == 1
harness = (root / "xlsx-array-field-cursor-tests.rs").read_text()
extra = r"""
#[test]
fn formula_retirement_transfer_preserves_allocation_and_refuses_short_grant() {
 let range="A1"; let value="=some formula"; let mut c=ArrayFieldsCursor::default();
 loop { let q=c.demand(value); if c.step(range,value,q).unwrap(){break} }
 assert!(c.retains_formula()); let capacity=c.retained_formula_capacity(); assert!(capacity>=value.len()-1);
 c.begin_close(); let mut output=None; let quote=ArrayFieldsCursor::retirement_transfer_demand();
 let mut short=quote; short.copy-=1; assert!(!c.take_retirement_formula(&mut output,short));
 assert!(c.retains_formula()); assert!(c.take_retirement_formula(&mut output,quote));
 assert!(c.retirement_is_empty()); let text=output.unwrap(); assert_eq!(text,"some formula"); assert_eq!(text.capacity(),capacity);
}
"""
with tempfile.TemporaryDirectory(prefix="xlsx-retirement-", dir=root / "🗑️generated") as folder:
    temp = Path(folder)
    (temp / "cursor.rs").write_text(cursor.replace(anchor, addition + anchor))
    start = harness.index('#[path = "') + len('#[path = "')
    end = harness.index('"', start)
    range_path = (root / harness[start:end]).resolve()
    harness = harness[:start] + str(range_path) + harness[end:]
    replacement = '#[path = "' + str((temp / "cursor.rs").resolve()) + '"] mod field_cursor;'
    harness = harness.replace('#[path = "xlsx-array-field-cursor.rs"] mod field_cursor;', replacement)
    (temp / "tests.rs").write_text(harness.replace('include_str!("xlsx-array-field-cases.tsv")', 'include_str!("' + str((root / "xlsx-array-field-cases.tsv").resolve()) + '")') + extra)
    exe = temp / "tests"
    subprocess.run([shutil.which("rustc"), "--edition=2021", "--test", str(temp / "tests.rs"), "-o", str(exe)], check=True, timeout=30)
    subprocess.run([str(exe)], check=True, timeout=30)
