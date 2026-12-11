"""📚️ Compare the live EN 16798-17 documentary report to an independent SQLite projection."""

import csv
from pathlib import Path
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
artifact = next(workspace.glob("✏️s/🔌️plugins/📕️norm/*/🌬️din16798/🏅*/🔖*/🪆*/✳*"))
module = artifact / "🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection"
fixture = artifact / "🧪️tests/🧫️fixtures/🔎️inspection/📋️documentation.tsv"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din16798-inspection.rs"
binary = source.with_suffix(".exe")
module_path = Path("../" * len(generated.relative_to(workspace).parts)) / module.relative_to(workspace)
source.write_text(r'''
extern crate self as semio_s_artifact_norm_din16798_model;
extern crate self as semio_s_plugin_norm_compliance;

use std::io::{self, BufRead};

pub struct VentSystemDocument {
    pub id: String,
    pub inspection_evidence: Option<Evidence>,
}
pub struct Evidence {
    pub original_documents: String,
    pub original_documents_basis: String,
    pub subsequent_alterations: String,
    pub subsequent_alterations_basis: String,
    pub design_documentation: String,
    pub system_characteristics: String,
    pub operations_and_maintenance: String,
    pub visual_survey: String,
    pub inspection_report: String,
    pub recommendations: String,
}

#[derive(Clone, Copy)]
pub enum AnnexChoice { En, De }
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum CheckStatus { Info, UnverifiedBasis }
pub struct ClauseId;
impl ClauseId { pub fn new(_: &str, _: &str, _: &str) -> Self { Self } }
pub struct CheckResult { id: String, status: CheckStatus }
impl CheckResult {
    pub fn assess(id: String, _: &str, _: ClauseId, path: String, _: (String, String)) -> Self {
        assert_eq!(path, "ventSystems[id=duct].inspectionEvidence");
        Self { id, status: CheckStatus::UnverifiedBasis }
    }
    pub fn annex(self, _: AnnexChoice) -> Self { self }
    pub fn status(mut self, status: CheckStatus) -> Self { self.status = status; self }
    pub fn explanation(self, (en, de): (String, String)) -> Self {
        assert!(!en.is_empty() && !de.is_empty() && en != de);
        self
    }
    pub fn build(self) -> Self { self }
}

#[path = "MODULE_PATH/🦀️.rs"] mod part_17_inspection;
#[path = "MODULE_PATH/🧾️report/🦀️.rs"] mod report;
pub fn loc(en: &str, de: &str) -> (String, String) { (en.into(), de.into()) }
pub fn vent_subject(_: &VentSystemDocument, path: String) -> String { path }

fn main() {
    let mut system = VentSystemDocument { id: "duct".into(), inspection_evidence: None };
    let mut checks = vec![];
    report::extend(&system, AnnexChoice::En, &mut checks);
    assert_eq!(checks.len(), 2);
    assert!(checks.iter().all(|c| c.status == CheckStatus::UnverifiedBasis));
    for input in io::stdin().lock().lines() {
        let input = input.unwrap();
        let data: Vec<_> = input.split('\t').map(String::from).collect();
        let [original_documents, original_documents_basis, subsequent_alterations,
            subsequent_alterations_basis, design_documentation, system_characteristics,
            operations_and_maintenance, visual_survey, inspection_report, recommendations] = data.try_into().ok().unwrap();
        system.inspection_evidence = Some(Evidence {
            original_documents, original_documents_basis, subsequent_alterations, subsequent_alterations_basis,
            design_documentation, system_characteristics, operations_and_maintenance,
            visual_survey, inspection_report, recommendations,
        });
        checks.clear();
        report::extend(&system, AnnexChoice::De, &mut checks);
        assert_eq!(checks[0].id, "din16798-17.pre-inspection-documents.duct");
        assert_eq!(checks[1].id, "din16798-17.inspection-evidence.duct");
        println!("{}\t{}", u8::from(checks[0].status == CheckStatus::Info), u8::from(checks[1].status == CheckStatus::Info));
    }
}
'''.replace("MODULE_PATH", module_path.as_posix()), encoding="utf-8")
subprocess.run(
    ["repo", "tools", "exec", "--light", "rustc", "--", "--edition", "2024",
     str(source), "-o", str(binary)], check=True, cwd=workspace,
)

with fixture.open(newline="", encoding="utf-8") as file:
    cases = list(csv.reader(file, delimiter="\t"))[1:]
input_text = "".join("\t".join(row[1:-2]) + "\n" for row in cases)
rust = subprocess.check_output([binary], text=True, input=input_text).splitlines()
with sqlite3.connect(":memory:") as db:
    for row, production in zip(cases, rust, strict=True):
        expected = db.execute("""
            WITH evidence(ostate, obasis, astate, abasis, design, characteristics, maintenance, survey, report, recommendations)
                AS (VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)),
            aggregate AS (SELECT ostate IN ('reviewed','noneAvailable') AND length(trim(obasis)) > 0
                  AND astate IN ('reviewed','noneAvailable','noneKnown') AND length(trim(abasis)) > 0 AS reviewed,
                length(trim(survey)) > 0 AS visited, design, characteristics, maintenance, report, recommendations FROM evidence)
            SELECT reviewed AND visited AND min(length(trim(design)), length(trim(characteristics)), length(trim(maintenance))) > 0,
                   reviewed AND visited AND min(length(trim(report)), length(trim(recommendations))) > 0 FROM aggregate
        """, row[1:-2]).fetchone()
        assert tuple(map(int, production.split("\t"))) == expected == tuple(map(int, row[-2:])), row[0]
print(f"DIN EN 16798-17 production draft checks matched SQLite for {len(cases)} evidence cases.")
