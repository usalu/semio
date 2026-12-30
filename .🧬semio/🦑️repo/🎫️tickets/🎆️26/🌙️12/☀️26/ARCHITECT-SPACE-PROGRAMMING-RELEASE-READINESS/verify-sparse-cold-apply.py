import json
import os
import re
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

source = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs")
fixture = json.loads(Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔺️diff/📦️cold-apply/🔣️.json").read_text(encoding="utf-8"))
text = source.read_text(encoding="utf-8")
collection = text[text.index("macro_rules! program_collections"):text.index("//#endregion 🔖️CollectionList")]
algebra = text[text.index("//#region 🔖️ProgramDiffAlgebra"):text.index("impl MutationDiff<ProgramSnapshot>")]
start = text.index("impl MutationDiff<ProgramSnapshot>")
end = text.index("//#endregion 🔖️ProgramDiffAlgebra", start)
application = text[start:end]
start = text.index("fn compose_edit<E>(")
end = text.index("//#endregion 🔖️SectionEdits", start)
section_composition = text[start:end]
registers = re.findall(r'\b([a-z][a-z0-9_]*)\s+"[A-Za-z]+"', collection)
assert len(registers) >= 60 and len(registers) == len(set(registers))
sections = ["meta", "project", "governance"]
schema = '''
#![allow(dead_code, unused_macros)]
extern crate self as protocol;
trait MutationDiff<P> {}
trait ColdMutationDiff<P> {
    fn absorb(&mut self, other: Self);
    fn apply(&self, unpublished: &mut P, capability: ApplyCapability) -> MutationApplyResult<()>;
}
trait DiffAlgebra<P> {
    fn is_empty(&self) -> bool;
}
trait ColdDiffAlgebra<P> {
    fn inverse(&self, base: &P) -> Self;
}
#[derive(Clone, Copy)]
struct ApplyCapability;
#[derive(Debug)]
struct Fault(Vec<&'static str>);
impl Fault {
    fn under(mut self, route: [&'static str; 1]) -> Self {
        self.0.insert(0, route[0]);
        self
    }
}
type MutationApplyResult<T> = Result<T, Fault>;
struct Edit(String);
type ProgramMetaEdit = Edit;
type ProjectDefinitionEdit = Edit;
type GovernanceEdit = Edit;
impl Edit {
    fn write(&self, slot: &mut String, _: ApplyCapability) -> MutationApplyResult<()> {
        slot.clone_from(&self.0);
        Ok(())
    }
    fn prepare(&self, _: &String, _: ApplyCapability) -> MutationApplyResult<String> {
        Ok(self.0.clone())
    }
    fn compose(self, later: Self) -> Self { later }
    fn undo(&self, base: &String) -> Self { Self(base.clone()) }
    fn is_empty(&self) -> bool { false }
}
#[derive(Default)]
enum Delta {
    #[default]
    Empty,
    Insert(String),
    Refuse,
}
impl Delta {
    fn commit_onto(&self, register: &Vec<String>, _: ApplyCapability) -> MutationApplyResult<Vec<String>> {
        match self {
            Self::Refuse => Err(Fault(vec!["missing"])),
            Self::Empty => Ok(register.clone()),
            Self::Insert(value) => {
                let mut next = register.clone();
                next.push(value.clone());
                Ok(next)
            }
        }
    }
    fn absorb(&mut self, later: Self) { *self = later; }
    fn is_empty(&self) -> bool { matches!(self, Self::Empty) }
    fn inverse(&self, _: &Vec<String>) -> Self { Self::Empty }
}
mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub mod snapshot {
    pub fn knowledge_child_from_records(records: &[String]) -> usize { records.len() }
    pub fn benchmarks_child_from_records(records: &[String]) -> usize { records.len() }
} } } } } }
'''
snapshot_fields = ["schema: String", "knowledge: usize", "benchmarks: usize", "knowledge_payload: Vec<String>", "benchmarks_payload: Vec<String>"]
snapshot_fields += [f"{field}: String" for field in sections]
snapshot_fields += [f"{field}: Vec<String>" for field in registers]
schema += "\n#[derive(Clone, Debug, Default, PartialEq)]\nstruct ProgramSnapshot { " + ",".join(snapshot_fields) + " }\n"
diff_fields = ["schema: Option<String>", "knowledge: Option<Delta>", "benchmarks: Option<Delta>"]
diff_fields += [f"{field}: Option<Edit>" for field in sections]
diff_fields += [f"{field}: Option<Delta>" for field in registers]
schema += "\n#[derive(Default)]\nstruct ProgramDiff { " + ",".join(diff_fields) + " }\n"
main = '''
fn main() {
    let before_title = TITLE_BEFORE;
    let accepted_title = TITLE_ACCEPTED;
    let refused_title = TITLE_REFUSED;
    let mut base = ProgramSnapshot {
        meta: before_title.into(),
        stakeholders: vec!["existing".into()],
        knowledge_payload: vec!["knowledge".into()],
        ..Default::default()
    };
    let unchanged = base.stakeholders.as_ptr();
    let unchanged_knowledge = base.knowledge_payload.as_ptr();
    let valid = ProgramDiff {
        meta: Some(Edit(accepted_title.into())),
        reports: Some(Delta::Insert("report".into())),
        ..Default::default()
    };
    valid.apply(&mut base, ApplyCapability).unwrap();
    assert_eq!(base.meta, accepted_title);
    assert_eq!(base.reports, ["report"]);
    assert_eq!(base.stakeholders.as_ptr(), unchanged);
    assert_eq!(base.knowledge_payload.as_ptr(), unchanged_knowledge);
    let unchanged_reports = base.reports.as_ptr();
    let before = base.clone();
    let invalid = ProgramDiff {
        meta: Some(Edit(refused_title.into())),
        stakeholders: Some(Delta::Insert("unpublished stakeholder".into())),
        reports: Some(Delta::Refuse),
        ..Default::default()
    };
    let error = invalid.apply(&mut base, ApplyCapability).unwrap_err();
    assert_eq!(error.0, ["reports", "missing"]);
    assert_eq!(base, before);
    assert_eq!(base.reports.as_ptr(), unchanged_reports);
    let children = ProgramDiff {
        knowledge: Some(Delta::Insert("another knowledge row".into())),
        benchmarks: Some(Delta::Insert("benchmark row".into())),
        ..Default::default()
    };
    children.apply(&mut base, ApplyCapability).unwrap();
    assert_eq!((base.knowledge, base.benchmarks), (2, 1));
    assert_eq!(base.stakeholders.as_ptr(), unchanged);
    let mut composed = ProgramDiff::default();
    assert!(composed.is_empty());
    let undo = valid.inverse(&before);
    assert!(!undo.is_empty());
    composed.absorb(valid);
    assert!(!composed.is_empty());
    assert_eq!(composed.meta.as_ref().unwrap().0, accepted_title);
    println!("Actual cold apply and its collection macros preserved untouched allocations and rejected a late fault atomically across {} typed slots.", SLOTS);
}
'''
for key in ("before", "accepted", "refused"):
    main = main.replace("TITLE_" + key.upper(), json.dumps(fixture[key], ensure_ascii=False))
main = main.replace("SLOTS", str(len(registers)))
body = schema + section_composition + collection + algebra + application + main
gen = Path(__file__).parent / "🗑️generated"
gen.mkdir(exist_ok=True)
with TemporaryDirectory(dir=gen, prefix="cold-") as work:
    src = Path(work) / "cold_apply.rs"
    binary = Path(work) / ("cold_apply.exe" if os.name == "nt" else "cold_apply")
    src.write_text(body, encoding="utf-8")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", str(src), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
