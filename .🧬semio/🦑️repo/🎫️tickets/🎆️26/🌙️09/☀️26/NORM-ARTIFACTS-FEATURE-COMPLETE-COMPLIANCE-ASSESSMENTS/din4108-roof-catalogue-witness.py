from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

ticket = Path(__file__).resolve().parent
branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
source = branch.parent / "🏠️roof-cases/🦀️.rs"
compiler = witness_compiler(sys.argv[1:])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
fixtures = [
    ["DINA-12", "variable-roof-sd", "variable_roof", "report", [["figure", 0]], [["wet_rh", 1], ["wet_sd", 2], ["dry_rh", 3], ["dry_sd", 4], ["room_r", 5], ["total_r", 6]], 7],
    ["DINA-13", "inverted-roof", "inverted_roof", "record", [], [["mass", 0], ["resistance", 1]], 2],
    ["DINA-14", "joist-roof", "joist_roof", "record", [["cover", 2], ["layer3_record", 7]], [["height", 0], ["share", 1], ["absorptance", 3], ["layer2_sd", 4], ["layer4_sd", 5], ["layer3_sd", 6]], 8],
    ["DINA-15", "under-rafter-roof", "under_rafter", "record", [], [["outboard_sd", 0], ["insulation_sd", 1], ["room_share", 2]], 3],
    ["DINA-16", "retrofit-roof", "retrofit_roof", "record", [["cover", 4], ["above_material", 5], ["compression", 7]], [["underlay_sd", 0], ["boards", 1], ["wool", 2], ["rafters", 3], ["above_thickness", 6]], 8],
    ["DINA-17", "above-structure-roof", "above_roof", "record", [["route", 0], ["timber", 3], ["cover", 5]], [["sd", 1], ["insulation_sd", 2], ["share", 4], ["waterproofing_sd", 6]], 7],
    ["DINA-18", "fibre-rafter-roof", "fibre_roof", "record", [["figure", 0], ["underlay", 1], ["cover", 8]], [["underlay_sd", 2], ["above_r", 3], ["airtight_sd", 4], ["cavity", 5], ["inside_r", 6], ["inside_sd", 7]], 9],
    ["DINA-19", "foam-rafter-roof", "foam_roof", "record", [["figure", 0], ["cavity_material", 1], ["cover", 7], ["rafter_visibility", 8]], [["exterior_sd", 2], ["foam_sd", 3], ["thickness", 4], ["cavity_r", 5], ["cavity_share", 6]], 9],
    ["DINA-20", "foam-roof-diffusion", "foam_diffusion", "record", [["figure", 0], ["mode", 1]], [["air_sd", 2], ["lining_sd", 3], ["room_share", 4]], 5],
    ["DINA-25", "aerated-concrete-roof", "aac_roof", "record", [["build_up", 0], ["waterproofing", 1], ["no_vapour", 2], ["no_insulation", 3]], [], 4]
]
rust_string = lambda value: json.dumps(value, ensure_ascii=False)
rust_keys = lambda values: "&[" + ",".join(f"({rust_string(key)},{index})" for key, index in values) + "]"
scenarios = [
    "(" + ",".join((rust_string(entry), rust_string((branch / (fixture + ".tsv")).as_posix()), rust_string(prefix),
                    rust_string(record), rust_keys(texts), rust_keys(numbers), str(expected))) + ")"
    for entry, fixture, prefix, record, texts, numbers, expected in fixtures
]
stub = (ticket / "din4108-witness-host.rs").read_text(encoding='utf-8')
program = stub + '''
extern crate self as semio_s_artifact_norm_din4108_construction_rules;
#[path = RULES] mod construction_rules;
pub use construction_rules::*;
#[path = CATALOGUE] mod roof_catalogue;
''' + r'''
use design_case::CaseCatalogue;
use roof_catalogue::Din4108RoofCases;
fn main() {
    type Fixture = (&'static str, &'static str, &'static str, &'static str, &'static [(&'static str, usize)], &'static [(&'static str, usize)], usize);
    let fixtures: &[Fixture] = CASES;
    let entries = Din4108RoofCases::entries();
    assert_eq!(entries.len(), fixtures.len());
    let vocabulary = Din4108RoofCases::vocabulary();
    let mut total = 0;
    for &(id, path, prefix, record, texts, numbers, expected) in fixtures {
        let entry = entries.iter().find(|entry| entry.id == id).unwrap();
        assert_eq!(vocabulary.iter().filter(|input| input.scope == id).count(), entry.inputs.len());
        for key in entry.inputs {
            assert_eq!(vocabulary.iter().filter(|input| input.scope == id && input.key == *key).count(), 1);
        }
        let source = std::fs::read_to_string(path).unwrap();
        for row in source.lines().skip(1) {
            let columns: Vec<_> = row.split('\t').collect();
            let mut case = Din4108RoofCases::new_document_case(entry, "roof");
            let basis = format!("{prefix}_basis");
            if entry.inputs.contains(&basis.as_str()) { case.values.texts.insert(basis, "confirmed".into()); }
            for &(key,index) in texts {
                case.values.texts.insert(format!("{prefix}_{key}"), columns[index].into());
            }
            for &(key,index) in numbers {
                if let Ok(value) = columns[index].parse() { case.values.numbers.insert(format!("{prefix}_{key}"), value); }
            }
            let unverified = Din4108RoofCases::evaluate(entry, AnnexChoice::De, &case);
            assert!(!unverified.is_empty());
            assert!(unverified.iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
            case.values.texts.insert(format!("{prefix}_{record}"), "Documented evidence".into());
            let actual: Vec<_> = Din4108RoofCases::evaluate(entry, AnnexChoice::De, &case).into_iter().map(|result| result.status).collect();
            let expected: Vec<_> = columns[expected..].iter().filter_map(|value| match *value {
                "pass" => Some(CheckStatus::Pass), "fail" => Some(CheckStatus::Fail), "warning" => Some(CheckStatus::Warning), "info" => Some(CheckStatus::Info),
                "not-applicable" => Some(CheckStatus::NotApplicable), "unverified" => Some(CheckStatus::UnverifiedBasis),
                "-" => None, other => panic!("Unexpected fixture status {other}"),
            }).collect();
            assert_eq!(actual, expected, "{id} {row}");
            total += 1;
        }
    }
    println!("Actual authored Rust roof catalogue routed {total} cases across {} entries with a narrow compliance-host stub.", entries.len());
}
'''
program = (program.replace("RULES", rust_string((branch / "🦀️.rs").as_posix()))
                  .replace("CATALOGUE", rust_string(source.as_posix()))
                  .replace("CASES", "&[" + ",\n".join(scenarios) + "]"))
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "roof-catalogue.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)

with sqlite3.connect(":memory:") as sql:
    for row in (branch / "aerated-concrete-roof.tsv").read_text(encoding='utf-8').splitlines()[1:]:
        *conditions, expected = row.split("\t")
        oracle, = sql.execute("""
            WITH evidence(begin, waterproofing, underside, insulation) AS (VALUES (?, ?, ?, ?))
            SELECT CASE WHEN 'no' IN (begin,waterproofing,underside,insulation) THEN 'fail'
                        WHEN begin = 'yes' AND waterproofing = 'yes' AND underside = 'yes' AND insulation = 'yes'
                        THEN 'pass' ELSE 'unverified' END FROM evidence
        """, conditions).fetchone()
        assert oracle == expected, row
print("SQLite independently verifies the nine aerated-concrete roof rows.")
