from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

ticket = Path(__file__).resolve().parent
stub = (ticket / 'din4108-witness-host.rs').read_text(encoding='utf-8')
production = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🌬️part-7').resolve()
output = ticket / '🗑️generated'
output.mkdir(exist_ok=True)
generated = output / 'din4108-connections.rs'
binary = output / 'din4108-connections.exe'
runner = r'''
#[path="CONNECTION_SOURCE"]
mod production;
use design_case::{CaseCatalogue, DesignCase, Values};
use production::ConnectionCases;

fn main() {
    let entries = ConnectionCases::entries();
    assert_eq!(entries.iter().map(|entry| entry.id).collect::<Vec<_>>(), ["DINL-04", "DINL-05"]);
    assert_eq!(ConnectionCases::vocabulary().len(), 12);
    assert!(entries.iter().all(|entry| ConnectionCases::contains(entry.id)));
    assert!(!ConnectionCases::contains("DINM-04"));
    let mut case = DesignCase { id: "p1".into(), values: Values::default(), ..DesignCase::default() };
    let fixture = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in fixture.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        case.values.texts.clear();
        case.values.numbers.clear();
        for (index, key) in [(0, "detail"), (1, "plan"), (2, "product"), (5, "inspection"), (6, "seal")] {
            case.values.texts.insert(format!("penetration_{key}"), c[index].into());
        }
        for (index, key) in [(3, "available"), (4, "required")] {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(format!("penetration_{key}"), value); }
        }
        let status = |value| match value { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        let report = ConnectionCases::evaluate(&entries[1], AnnexChoice::De, &case);
        assert_eq!([report[0].status,report[1].status], [status(c[7]),status(c[8])], "{row}");
    }
    let report = ConnectionCases::evaluate(&entries[0], AnnexChoice::De, &case);
    assert_eq!([report[0].status,report[1].status], [CheckStatus::UnverifiedBasis; 2]);
    println!("Actual DIN 4108 connection catalogue compiled and routed both window and penetration cases.");
}
'''
try:
    generated.write_text(stub + runner.replace('CONNECTION_SOURCE', (production / 'connections.rs').as_posix()), encoding='utf-8')
    compiler = witness_compiler(sys.argv[1:])
    subprocess.run(compiler + ['--edition', '2021', str(generated), '-o', str(binary)], check=True)
    subprocess.run([str(binary), str(production / '🔌️penetration/🧪️cases.tsv')], check=True)
finally:
    generated.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
