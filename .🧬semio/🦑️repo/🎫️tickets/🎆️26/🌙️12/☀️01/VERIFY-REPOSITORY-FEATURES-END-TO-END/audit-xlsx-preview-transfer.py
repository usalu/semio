"""🧪 Exercise live preview transfer with staged prefix and current authority and range checks."""
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
paths = runpy.run_path(str(ticket / "stage-xlsx-preview-transfer.py"))
patch = type("PatchPaths", (), paths)
staged = {path: path.read_text() for path in (patch.address, patch.vacancy, patch.preview)}
address = staged[patch.address]
authority = address[address.index("pub struct XlsxWorksheetAuthority"):address.index("/// 📦️ Owns all traversal state")]
vacancy = staged[patch.vacancy]
bounds = vacancy[vacancy.index("pub fn validate_array_creation_bounds"):vacancy.index("/// 🛡️ Checks merge")]
preview = staged[patch.preview]
transfer = preview[preview.index("    pub fn take_from_worksheet"):preview.index("    /// ⏭️ Advances formula content")]
creation_bounds = next(line for line in preview.splitlines() if line.startswith("fn array_creation_bounds(")).replace("create_array_formula::CreateArrayFormula", "ArrayCreation")
prefix = (ticket / "xlsx-array-retained-prefix.rs").read_text()
lookup = prefix[prefix.index("    fn lookup_transfer_bytes()"):prefix.index("    fn lookup_retirement_demand(")]
transition = prefix[prefix.index("    fn preview_transfer_bytes()"):prefix.index("    /// 💾 Admits a previously quoted")]
close = prefix[prefix.index("    pub fn next_close_payload_bytes("):prefix.index("    /// 📤 Transfers the completed preview")]
close = close.replace("pub fn next_close_payload_bytes", "fn next_close_payload_bytes", 1)
retirement_variant = prefix[prefix.index("pub enum PrefixRetirementPayload"):prefix.index("impl ArrayPrefix {")]
advance_retirement = prefix[prefix.index("    pub fn next_release("):prefix.index("    /// 📉 Releases at most one quoted cursor allocation")]
binding_retirement = address[address.index("    pub fn retire_snapshot_binding("):address.index("    /// 📉️ Quotes the allocation freed")]
support = r"""
use std::sync::Arc;
type Rectangle = (u32, u32, u32, u32);
const XLSX_MAX_COLUMN: u32 = 16383;
const XLSX_MAX_ROW: u32 = 1048576;
use std::mem::size_of;
use cell_address::XlsxWorksheetAuthority;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { LookupTransfer, LookupRetire, Preview, Closing }
enum PrefixDemand { Release(usize), PayloadRetirementRequired }
struct WorksheetAddressCursor { release: usize, snapshot: Option<std::sync::Weak<XlsxSnapshot>>, closing: bool }
impl WorksheetAddressCursor {
    fn next_release_bytes(&self) -> usize { self.release }
    fn finish_authority(&mut self, snapshot: &Arc<XlsxSnapshot>) -> Result<XlsxWorksheetAuthority, String> {
        self.check_snapshot(snapshot)?;
        Ok(cell_address::fixture(snapshot))
    }

    fn check_snapshot(&self, snapshot: &XlsxSnapshot) -> Result<(), &'static str> {
        if self.snapshot.as_ref().is_some_and(|owner| !std::ptr::eq(owner.as_ptr(), snapshot)) { return Err("wrong snapshot"); }
        Ok(())
    }
}
struct ArrayPrefix {
    owner: Option<Arc<XlsxSnapshot>>, cursor: WorksheetAddressCursor, phase: Phase,
    authority: Option<cell_address::XlsxWorksheetAuthority>, formula: Option<String>,
    bounds: Rectangle, preview: Option<ArrayCreationPreview>,
    sheet: Option<String>, lookup_binding_retired: bool,
}
pub struct XlsxSnapshot { _allocation: u8 }
pub struct XlsxWorksheetAddress { _part: String }
pub struct ArrayCreation {
    worksheet: XlsxWorksheetAddress, first_row: u32, first_col: u32,
    last_row: u32, last_col: u32, formula: String,
}
struct ArrayCreationVacancyCursor(Rectangle);
impl ArrayCreationVacancyCursor {
    fn new(bounds: Rectangle) -> Self { Self(bounds) }
    fn is_retiring(&self) -> bool { false }
    fn is_complete(&self) -> bool { true }
}
#[derive(Default)] struct FormulaContentCursor;
struct ArrayCreationPreview {
    snapshot: Arc<XlsxSnapshot>, creation: Option<ArrayCreation>, part_index: usize,
    vacancy: ArrayCreationVacancyCursor, content: Option<FormulaContentCursor>, refused: bool, anchor_formula: Option<(usize,usize,usize)>,
}
"""
law = r"""
#[test]
fn lookup_authority_transfer_is_separate_and_funded() {
    let owner = Arc::new(XlsxSnapshot { _allocation: 0 });
    let cursor = WorksheetAddressCursor { release: 0, snapshot: Some(Arc::downgrade(&owner)), closing: false };
    let mut prefix = ArrayPrefix {
        owner: Some(Arc::clone(&owner)), cursor, phase: Phase::LookupTransfer, authority: None,
        formula: Some("=A1".into()), bounds: (2,1,3,1), preview: None, sheet: None,
        lookup_binding_retired: false,
    };
    let quote = ArrayPrefix::lookup_transfer_bytes();
    assert_eq!(prefix.transfer_lookup(quote - 1).unwrap(), None);
    assert!(prefix.authority.is_none() && prefix.phase == Phase::LookupTransfer);
    assert_eq!(Arc::weak_count(&owner), 1);
    let foreign = Arc::new(XlsxSnapshot { _allocation: 0 });
    prefix.owner = Some(foreign);
    assert!(prefix.transfer_lookup(quote).is_err());
    assert!(prefix.authority.is_none() && prefix.phase == Phase::LookupTransfer);
    prefix.owner = Some(Arc::clone(&owner));
    assert_eq!(prefix.transfer_lookup(quote).unwrap(), Some(quote));
    assert!(prefix.authority.as_ref().unwrap().matches_snapshot(&owner) && prefix.phase == Phase::LookupRetire);
    assert!(prefix.transfer_lookup(quote).is_err());
    assert_eq!(Arc::weak_count(&owner), 2);
}

#[test]
fn refusal_leaves_both_inputs_and_success_moves_them() {
    let owner = Arc::new(XlsxSnapshot { _allocation: 0 });
    let other = Arc::new(XlsxSnapshot { _allocation: 0 });
    let mut worksheet = Some(cell_address::fixture(&owner));
    let mut formula = Some(String::from("SUM(A1:A2)"));
    let backing = formula.as_ref().unwrap().as_ptr();
    for (snapshot, bounds) in [(&other, (2,1,3,1)), (&owner, (0,1,3,1))] {
        assert!(ArrayCreationPreview::take_from_worksheet(snapshot, &mut worksheet, bounds, &mut formula).is_err());
        assert!(worksheet.is_some());
        assert_eq!(Arc::strong_count(&owner), 1);
        assert_eq!(formula.as_ref().unwrap().as_ptr(), backing);
    }
    assert!(ArrayCreationPreview::take_from_worksheet(&owner, &mut worksheet, (2,1,3,1), &mut None).is_err());
    assert!(worksheet.is_some());
    let prefix = ArrayCreationPreview::take_from_worksheet(&owner, &mut worksheet, (2,1,3,1), &mut formula).unwrap();
    assert!(worksheet.is_none() && formula.is_none());
    assert!(Arc::ptr_eq(&owner, &prefix.snapshot));
    assert_eq!(prefix.part_index, 9);
    assert_eq!(prefix.vacancy.0, (2,1,3,1));
    assert_eq!(prefix.creation.unwrap().formula.as_ptr(), backing);
}
#[test]
fn transfer_waits_for_release_and_exact_copy_quote() {
    let owner = Arc::new(XlsxSnapshot { _allocation: 0 });
    let formula = String::from("SUM(A1:A2)");
    let pointer = formula.as_ptr();
    let mut prefix = ArrayPrefix {
        cursor: WorksheetAddressCursor { release: 4, snapshot: None, closing: false }, phase: Phase::LookupRetire,
        sheet: None, lookup_binding_retired: false,
        authority: Some(cell_address::fixture(&owner)), formula: Some(formula),
        bounds: (2,1,3,1), preview: None, owner: Some(owner),
    };
    let bytes = ArrayPrefix::preview_transfer_bytes();
    assert!(prefix.transfer_preview(bytes).is_err());
    prefix.cursor.release = 0;
    assert_eq!(prefix.transfer_preview(bytes - 1), Ok(None));
    assert!(prefix.authority.is_some() && prefix.formula.is_some() && prefix.preview.is_none());
    assert_eq!(Arc::strong_count(prefix.owner.as_ref().unwrap()), 1);
    assert_eq!(prefix.transfer_preview(bytes), Ok(Some(bytes)));
    assert!(prefix.authority.is_none() && prefix.formula.is_none());
    assert!(prefix.phase == Phase::Preview);
    assert!(prefix.transfer_preview(bytes).is_err());
    assert_eq!(prefix.preview.unwrap().creation.unwrap().formula.as_ptr(), pointer);
}

"""
law += r"""
#[test]
fn closing_moves_original_pointers_and_drops_weak_first() {
    let owner = Arc::new(XlsxSnapshot { _allocation: 0 });
    let text = String::from("SUM(A1:A2)");
    let pointer = text.as_ptr();
    let mut prefix = ArrayPrefix {
        cursor: WorksheetAddressCursor { release: 0, snapshot: Some(Arc::downgrade(&owner)), closing: false },
        phase: Phase::Closing, sheet: Some("Sheet".into()), lookup_binding_retired: false,
        authority: Some(cell_address::fixture(&owner)), formula: Some(text),
        bounds: (2,1,3,1), preview: None, owner: Some(Arc::clone(&owner)),
    };
    let mut out = None;
    let quote = prefix.next_close_payload_bytes().unwrap();
    assert!(!prefix.retire_lookup_binding(quote - 1).unwrap());
    assert_eq!(Arc::weak_count(&owner), 2);
    assert!(prefix.retire_lookup_binding(quote).unwrap());
    assert_eq!(Arc::weak_count(&owner), 1);
    let quote = prefix.next_close_payload_bytes().unwrap();
    assert!(!prefix.take_close_payload(quote - 1, &mut out).unwrap());
    assert!(prefix.take_close_payload(quote, &mut out).unwrap());
    assert!(prefix.take_close_payload(quote, &mut out).is_err());
    let Some(PrefixRetirementPayload::Worksheet(address)) = out.take() else { panic!("worksheet owner") };
    assert_eq!(address._part, "xl/worksheets/sheet10.xml");
    assert_eq!(Arc::weak_count(&owner), 0);
    assert!(prefix.take_close_payload(quote, &mut out).unwrap());
    let Some(PrefixRetirementPayload::Text(text)) = out.take() else { panic!("formula owner") };
    assert_eq!(text.as_ptr(), pointer);
    assert!(prefix.take_close_payload(quote, &mut out).unwrap());
    assert!(matches!(out.take(), Some(PrefixRetirementPayload::Text(name)) if name == "Sheet"));
    assert!(prefix.take_close_payload(quote, &mut out).unwrap());
    let Some(PrefixRetirementPayload::SnapshotAlias(snapshot)) = out.take() else { panic!("snapshot alias") };
    assert!(Arc::ptr_eq(&owner, &snapshot));
    assert!(prefix.next_close_payload_bytes().is_none());
}
"""
preview_unused = r"""
impl ArrayCreationPreview {
    fn next_release_bytes(&self) -> usize { unreachable!("fixture closes before vacancy starts") }
    fn take_retirement_diagnostic(&mut self) -> Option<String> { unreachable!("fixture closes before vacancy starts") }
    fn retirement_ready(&self) -> bool { unreachable!("fixture closes before vacancy starts") }
    fn into_retirement_parts(self) -> Result<(Arc<XlsxSnapshot>, Option<ArrayCreation>), Self> { unreachable!("fixture closes before vacancy starts") }
}
"""
fixture = r"""
pub(super) fn fixture(owner: &Arc<XlsxSnapshot>) -> XlsxWorksheetAuthority {
    XlsxWorksheetAuthority {
        snapshot: Arc::downgrade(owner),
        address: XlsxWorksheetAddress { _part: "xl/worksheets/sheet10.xml".into() },
        part_index: 9,
    }
}
"""
rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="preview-transfer-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n".join([support,bounds,creation_bounds,"mod cell_address { use super::*;",authority,fixture,"}", "impl ArrayCreationPreview {",transfer,"}", "impl WorksheetAddressCursor {",binding_retirement,"}",retirement_variant,preview_unused,"impl ArrayPrefix {",lookup,transition,advance_retirement,close,"}",law]), encoding="utf-8")
    executable = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc, "--edition=2021", "--test", "-A", "dead_code", str(source), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable), "--nocapture"], check=True, timeout=10)
