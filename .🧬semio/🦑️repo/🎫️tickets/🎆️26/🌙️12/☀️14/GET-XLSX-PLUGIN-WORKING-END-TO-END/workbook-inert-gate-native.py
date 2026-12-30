TESTS = r'''
use retained_command::__job::StepContext;
use sheet_inert_gate::{DetachedWorksheetView, SheetInertCursor, SheetInertGate, SheetInertStep};
use workbook_inert_gate::{WorkbookInertGate, WorkbookEligibilityDecision, WorkbookEligibilityStep};


fn check_record_grants(
    cx: &mut StepContext<'_>,
    mut record: impl FnMut(&mut StepContext<'_>) -> Result<WorkbookEligibilityStep, retained_command::__job::OriginalTurnFailure>,
) -> Result<WorkbookEligibilityStep, retained_command::__job::OriginalTurnFailure> {
    cx.issuer = 2;
    assert!(record(cx).is_err());
    cx.issuer = 1;
    cx.allowed = false;
    assert_eq!(record(cx).unwrap(), WorkbookEligibilityStep::Waiting);
    cx.allowed = true;
    record(cx)
}
fn check_case(
    label: &str, formula: &[bool], observed: &[usize], acknowledgements: &[usize], closed: bool, expected: &str, mode: usize,
) {
    let parts = formula.iter().map(|has_formula| {
        let payload = if *has_formula { vec![xml("f", &[], vec![])] } else { Vec::new() };
        let row = xml("row", &[], vec![xml("c", &[], payload)]);
        Part { document: Document { root: Some(xml("worksheet", &[("xmlns", SML_NS)], vec![xml("sheetData", &[], vec![row])])) } }
    }).collect();
    let read = OriginalWorksheetRead { snapshot: Snapshot { xml_parts: parts } };
    let other = OriginalWorksheetRead { snapshot: Snapshot { xml_parts: Vec::new() } };
    let mut cx = StepContext { allowed: false, retirement: false, issuer: 1, _m: std::marker::PhantomData };
    let source = workbook_source::WorkbookSource { id: 1, read: &read, index: Cell::new(0), complete: Cell::new(false) };
    let mut owner = None;
    assert!(!WorkbookInertGate::receive(&source, &read, &mut owner, &mut cx).unwrap());
    cx.allowed = true;
    WorkbookInertGate::receive(&source, &read, &mut owner, &mut cx).unwrap();
    let coverage = owner.as_mut().unwrap();
    assert!(coverage.decision(&other, &cx).is_err());
    let mut invalid = false;
    for (offset, index) in observed.iter().copied().enumerate() {
        let previous = acknowledgements.get(offset).copied().unwrap_or(offset);
        source.index.set(previous);
        let target = sheet_target::WorksheetTarget {
            root: read.snapshot.xml_parts[index].document.root.as_ref().unwrap(),
            live: Cell::new(true), admission: index as u64 + 1, staged: false, index, _p: std::marker::PhantomData,
        };

        let result = if mode == 2 {
            let path = worksheet_path_owner::WorksheetPathOwner { id: index as u64 + 2, _p: std::marker::PhantomData };
            let detached = worksheet_detached_target::DetachedWorksheetTarget {
                id: index as u64 + 1, path: path.id, source: source.id, root: target.root, index,
            };
            let mut cursor = None;
            let view = DetachedWorksheetView::new(&detached, &path, &source);
            SheetInertCursor::receive_detached(view, &read, &mut cursor, &mut cx).unwrap();
            let moved = Box::new((detached, path));
            let view = DetachedWorksheetView::new(&moved.0, &moved.1, &source);
            for _ in 0..10_000 {
                let turn = cursor.as_mut().unwrap().advance_detached(view, &read, &mut cx).unwrap();
                if matches!(turn, SheetInertStep::Eligible | SheetInertStep::Ineligible) { break; }
            }
            let item = cursor.as_ref().unwrap();
            let answer = check_record_grants(&mut cx, |cx| coverage.record_detached(view, item, cx));
            cx.retirement = true;
            assert!(SheetInertCursor::close_detached(&mut cursor, view, &read, &mut cx).unwrap());
            cx.retirement = false;
            answer
        } else if mode == 1 {
            let mut cursor = None;
            SheetInertCursor::receive(&target, &read, &mut cursor, &mut cx).unwrap();
            let moved = Box::new(target);
            for _ in 0..10_000 {
                let turn = cursor.as_mut().unwrap().advance(&moved, &read, &mut cx).unwrap();
                if matches!(turn, SheetInertStep::Eligible | SheetInertStep::Ineligible) { break; }
            }
            let item = cursor.as_ref().unwrap();
            let answer = check_record_grants(&mut cx, |cx| coverage.record_cursor(&source, &moved, item, cx));
            cx.retirement = true;
            assert!(SheetInertCursor::close(&mut cursor, &moved, &read, &mut cx).unwrap());
            cx.retirement = false;
            answer
        } else {
            let mut gate = None;
            SheetInertGate::receive(&target, &read, &mut gate, &mut cx).unwrap();
            for _ in 0..10_000 {
                let turn = gate.as_mut().unwrap().advance(&mut cx).unwrap();
                if matches!(turn, SheetInertStep::Eligible | SheetInertStep::Ineligible) { break; }
            }
            let gate_ref = gate.as_ref().unwrap();
            let answer = check_record_grants(&mut cx, |cx| coverage.record(&source, gate_ref, cx));
            cx.retirement = true;
            assert!(SheetInertGate::close(&mut gate, &mut cx).unwrap());
            cx.retirement = false;
            answer
        };
        match result {
            Err(_) => { invalid = true; break; }
            Ok(WorkbookEligibilityStep::Ineligible) => break,
            Ok(step) => assert_eq!(step, WorkbookEligibilityStep::Recorded),
        }
    }
    source.index.set(formula.len());
    source.complete.set(closed);
    let status = match coverage.decision(&read, &cx).unwrap() {
        Some(WorkbookEligibilityDecision::Ineligible) => "ineligible",
        Some(WorkbookEligibilityDecision::Eligible { .. }) => panic!("a workbook was eligible before completion"),
        None if invalid => "refused",
        None => match coverage.seal(&source, &mut cx) {
            Ok(WorkbookEligibilityStep::Eligible) => {
                assert_eq!(coverage.decision(&read, &cx).unwrap(), Some(WorkbookEligibilityDecision::Eligible { worksheets: formula.len() }));
                "eligible"
            },
            Err(_) => "refused",
            _ => panic!("unexpected completion outcome"),
        },
    };
    assert_eq!(status, expected, "{label}");
    cx.retirement = true;
    cx.allowed = false;
    assert!(!WorkbookInertGate::close(&mut owner, &mut cx).unwrap());
    cx.allowed = true;
    assert!(WorkbookInertGate::close(&mut owner, &mut cx).unwrap());
}
'''
from io import BytesIO
from pathlib import Path
import json
import subprocess
import tempfile

import openpyxl

ticket = Path(__file__).parent
owner = ticket / "sheet-inert-owner-probe.py"
script = owner.read_text()
scope = {"__file__": str(owner)}
exec(script[:script.index("tests=r")], scope)
base = scope["base"]
directory = base / "✏️editor/🧮️workbook-formulas"
fixture = json.loads((directory / "🧪️tests/workbook-inert-gate.json").read_text())

def workbook_formulas(case):
    if not case["sheets"]:
        return []
    book = openpyxl.Workbook()
    for i, name in enumerate(case["sheets"]):
        sheet = book.active if i == 0 else book.create_sheet()
        sheet.title = name
        sheet["A1"] = "=1+1" if case.get("formula") == i else i + 1
    stream = BytesIO()
    book.save(stream)
    reloaded = openpyxl.load_workbook(stream)
    assert reloaded.sheetnames == case["sheets"]
    return [sheet["A1"].data_type == "f" for sheet in reloaded.worksheets]

def expected_status(case, formulas):
    acknowledged = case.get("acknowledged", list(range(len(case["observed"]))))
    for sequence, (index, count) in enumerate(zip(case["observed"], acknowledged)):
        if index != sequence or count != sequence:
            return "refused"
        if formulas[index]:
            return "ineligible"
    if case.get("closed", False) and len(formulas) and case["observed"] == list(range(len(formulas))):
        return "eligible"
    return "refused"

calls = []
for case in fixture:
    formulas = workbook_formulas(case)
    oracle = expected_status(case, formulas)
    assert oracle == case["expected"], case
    flags = ", ".join(str(flag).lower() for flag in formulas)
    closed = str(case.get("closed", False)).lower()
    calls.append(
        f"for mode in [0, 1, 2] {{ check_case({json.dumps(case['name'])}, &[{flags}], &{case['observed']}, "
        f"&{case.get('acknowledged', [])}, {closed}, {json.dumps(oracle)}, mode); }}"
    )

preamble = scope["preamble"]
preamble = preamble.replace(
    "fn snapshot(&self)->&Snapshot{&self.snapshot}",
    "fn current(&self)->bool{true}fn snapshot(&self)->&Snapshot{&self.snapshot}",
)
preamble = preamble.replace(
    "pub struct WorkbookSource<'a>{pub id:u32,pub _p:std::marker::PhantomData<&'a ()>}",
    """use super::*;
pub struct WorkbookSource<'a>{pub id:u32,pub read:&'a OriginalWorksheetRead,pub index:Cell<usize>,pub complete:Cell<bool>}
impl WorkbookSource<'_>{
    pub fn matches_read(&self,read:&OriginalWorksheetRead,_:&retained_command::__job::StepContext<'_>)->Result<bool,ValueError>{Ok(std::ptr::eq(read,self.read))}
    pub fn acknowledged(&self,_:&retained_command::__job::StepContext<'_>)->Result<usize,ValueError>{Ok(self.index.get())}
    pub fn entry(&self,_:&retained_command::__job::StepContext<'_>)->Result<Option<(usize,&str,&str)>,ValueError>{
        Ok((!self.complete.get() && self.index.get()<self.read.snapshot.xml_parts.len()).then_some((self.index.get(),"worksheet","rId")))
    }
    pub fn is_complete(&self,_:&retained_command::__job::StepContext<'_>)->Result<bool,ValueError>{Ok(self.complete.get())}
}""",
)
preamble = preamble.replace("pub staged:bool,pub _p:", "pub staged:bool,pub index:usize,pub _p:")
preamble = preamble.replace("pub root:*const XmlNode}", "pub root:*const XmlNode,pub index:usize}")
preamble = preamble.replace("sheet_index:2,part_index:0", "sheet_index:self.index,part_index:self.index")
source = (directory / "workbook-inert-gate.rs").read_text().split("#[cfg(test)]", 1)[0]
text = "\n".join([
    preamble, *(scope["scope"][key] for key in ["names", "attribute", "axis", "revision", "cell"]),
    "mod formula_cell{use super::*;" + scope["formula"] + "}",
    "pub mod sheet_inert{use super::{XmlNode,WorksheetNamespaceCursor,WorksheetQualifiedNameCursor,WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus,MaterializedRevisionView,SML_NS,SML_NS_STRICT};use super::formula_cell::{FormulaScan,FormulaCellKind};" + scope["scan"] + "}",
    "mod sheet_inert_gate{" + scope["gate"] + "}",
    "mod workbook_inert_gate{" + source + "}",
    TESTS,
    "#[test] fn matches_openpyxl_rosters() {\n" + "\n".join(calls) + "\n}",
])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    binary = Path(scratch) / "coverage"
    compiler = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
    subprocess.run([compiler, "--edition=2021", "--test", "-A", "dead_code", "-", "-o", str(binary)], input=text, text=True, check=True)
    subprocess.run([str(binary)], check=True)
print(f"Actual workbook and worksheet coverage owners matched {len(fixture)} openpyxl roster cases")
