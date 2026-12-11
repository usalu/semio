import pathlib
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(parent.parent for parent in ticket.parents if parent.name == '.🧬semio')
production = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/**/🌉️bb-2-thermal-bridges/detail-corrigendum.rs'))
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
source = generated / 'din4108-detail-catalogue.rs'
binary = source.with_suffix('.exe')
source.write_text(r'''
extern crate self as semio_s_plugin_norm_compliance;
use std::collections::BTreeMap;
pub mod design_case {
    use super::*;
    pub trait CaseCatalogue {
        fn entries() -> Vec<CaseEntry>;
        fn vocabulary() -> &'static [InputSpec];
        fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult>;
    }
    pub struct CaseEntry { pub id: &'static str, pub part: &'static str, pub clause: &'static str, pub en: &'static str, pub de: &'static str, pub inputs: &'static [&'static str], pub geometry: Option<()> }
    #[derive(Default)] pub struct Values { pub texts: BTreeMap<String,String>, pub numbers: BTreeMap<String,f64> }
    #[derive(Default)] pub struct DesignCase { pub id: String, pub values: Values }
    pub struct InputChoice;
    impl InputChoice { pub const fn new(_: &str, _: &str, _: &str) -> Self { Self } }
    pub struct InputSpec;
    impl InputSpec {
        pub const fn text(_: &str, _: &str, _: &str) -> Self { Self }
        pub const fn number(_: &str, _: &str, _: &str, _: UnitId) -> Self { Self }
        pub const fn choice(_: &str, _: &str, _: &str, _: &[InputChoice]) -> Self { Self }
        pub const fn scope(self, _: &str) -> Self { self }
    }
}
#[derive(Copy,Clone)] pub enum AnnexChoice { De }
#[derive(Debug,PartialEq)] pub enum CheckStatus { Pass, Fail, Info, UnverifiedBasis }
pub enum UnitId { WattPerMetreKelvin, Millimetre }
pub struct ClauseId;
impl ClauseId { pub fn new(_: &str, _: &str, _: &str) -> Self { Self } }
#[derive(Clone)] pub struct LocalizedCopy;
impl LocalizedCopy { pub fn new(_: impl Into<String>, _: impl Into<String>) -> Self { Self } }
pub struct SubjectRef;
impl SubjectRef { pub fn new(_: &str, _: String, _: LocalizedCopy) -> Self { Self } }
pub struct CheckResult { pub status: CheckStatus }
pub struct Builder { status: CheckStatus }
impl CheckResult { pub fn assess(_: String, _: &str, _: ClauseId, _: SubjectRef, _: LocalizedCopy) -> Builder { Builder { status: CheckStatus::UnverifiedBasis } } }
impl Builder {
    pub fn annex(self, _: AnnexChoice) -> Self { self }
    pub fn status(mut self, status: CheckStatus) -> Self { self.status = status; self }
    pub fn explanation(self, _: LocalizedCopy) -> Self { self }
    pub fn build(self) -> CheckResult { CheckResult { status: self.status } }
}
''' + '\n#[path = ' + repr(str(production)).replace("'", '"') + ']\nmod production;\n' + r'''
use design_case::{CaseCatalogue, DesignCase};
fn main() {
    let entries = production::Din4108DetailCases::entries();
    let entry = entries.iter().find(|row| row.id == "DINT-05").unwrap();
    assert!(production::Din4108DetailCases::contains(entry.id));
    let mut case = DesignCase::default();
    case.id = "witness".into();
    case.values.texts.insert("detail_setback_figure".into(), "376".into());
    case.values.texts.insert("detail_setback_evidence".into(), "plan 1".into());
    for (value, expected) in [(300.0, CheckStatus::Pass), (300.1, CheckStatus::Fail), (-1.0, CheckStatus::UnverifiedBasis)] {
        case.values.numbers.insert("detail_setback_mm".into(), value);
        assert_eq!(production::Din4108DetailCases::evaluate(entry, AnnexChoice::De, &case).remove(0).status, expected);
    }
    let entry = entries.iter().find(|row| row.id == "DINT-06").unwrap();
    assert!(production::Din4108DetailCases::contains(entry.id));
    case.values.texts.insert("detail_category_a_evidence".into(), "section 3".into());
    for (figure, absence, expected) in [
        ("27", "", CheckStatus::Info), ("173", "", CheckStatus::UnverifiedBasis),
        ("173", "reviewed comparable details", CheckStatus::Info), ("0", "", CheckStatus::UnverifiedBasis),
    ] {
        case.values.texts.insert("detail_category_a_figure".into(), figure.into());
        case.values.texts.insert("detail_category_b_absence".into(), absence.into());
        assert_eq!(production::Din4108DetailCases::evaluate(entry, AnnexChoice::De, &case).remove(0).status, expected);
    }
    assert_eq!(entries.len(), 6);
    let notes = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let status = |value| match value { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
    for row in notes.lines().skip(1) {
        let [id, evidence, material4, minimum, expected, exterior, exterior_expected]: [&str; 7] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let entry = entries.iter().find(|row| row.id == id).unwrap();
        for (key, value) in [("detail_note_evidence", evidence), ("detail_note_material", material4), ("detail_note_wall_minimum", minimum), ("detail_note_exterior_insulation", exterior)] {
            case.values.texts.insert(key.into(), value.into());
        }
        let report = production::Din4108DetailCases::evaluate(entry, AnnexChoice::De, &case);
        assert_eq!(report[0].status, status(expected), "{row}");
        if exterior_expected == "-" { assert_eq!(report.len(), 1, "{row}"); }
        else { assert_eq!(report[1].status, status(exterior_expected), "{row}"); }
    }
    println!("Production catalogue routing: six entries, DINT-05 boundaries, DINT-06 references and 12 table notes pass.");
}
''', encoding='utf-8')
compiler = sys.argv[1:] or ['repo', 'tools', 'exec', '--light', 'rustc', '--']
subprocess.run(compiler + ['--edition', '2021', str(source), '-o', str(binary)], check=True, cwd=root)
subprocess.run([str(binary), str(production.with_name("detail-notes.tsv"))], check=True, cwd=root)
