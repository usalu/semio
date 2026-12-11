from pathlib import Path
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

ticket = Path(__file__).resolve().parent
branch = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧷️part-11-bonding')
output = ticket / '🗑️generated'
output.mkdir(exist_ok=True)
generated = output / 'din4108-bond-ageing.rs'
binary = output / 'din4108-bond-ageing.exe'
source = (branch / 'ageing.rs').resolve()
stub = (ticket / 'din4108-witness-host.rs').read_text(encoding='utf-8')
runner = r'''
use design_case::{DesignCase, Values};

mod production {
    #[path="AGEING_SOURCE"] mod ageing;
    use super::*;
    pub fn status(case: &DesignCase) -> CheckStatus { ageing::evaluate(AnnexChoice::De, case)[0].status }
    pub fn assert_registration() {
        let entry = ageing::entry();
        assert_eq!(entry.id, ageing::ENTRY);
        assert_eq!(entry.inputs.len(), ageing::INPUTS.len());
    }
}

fn main() {
    production::assert_registration();
    let fixture = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in fixture.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = DesignCase { id: "sample".into(), values: Values::default(), ..DesignCase::default() };
        for (index, key) in ["source", "application", "conditioning"].into_iter().enumerate() {
            case.values.texts.insert(format!("bond_ageing_{key}"), c[index].into());
        }
        if let Ok(days) = c[3].parse() { case.values.numbers.insert("bond_ageing_days".into(), days); }
        println!("{}", match production::status(&case) {
            CheckStatus::Info => "info", CheckStatus::Fail => "fail",
            CheckStatus::NotApplicable => "not-applicable", CheckStatus::UnverifiedBasis => "unverified",
            CheckStatus::Pass => panic!("a method review does not certify durability"),
        });
    }
}
'''
try:
    generated.write_text(stub + runner.replace('AGEING_SOURCE', source.as_posix()), encoding='utf-8')
    compiler = witness_compiler(sys.argv[1:])
    subprocess.run(compiler + ['--edition', '2021', str(generated), '-o', str(binary)], check=True)
    file = branch / 'ageing.tsv'
    actual = subprocess.check_output([str(binary), str(file)], text=True).splitlines()
    cases = file.read_text(encoding='utf-8').splitlines()[1:]
    db = sqlite3.connect(':memory:')
    assert len(cases) == len(actual)
    for row, output in zip(cases, actual):
        source, application, method, days, expected = row.split('\t')
        result = db.execute("""
            WITH fields AS (SELECT ? AS source, ? AS application, ? AS method, ? AS days)
            SELECT CASE WHEN trim(source) = '' THEN 'unverified'
                        WHEN application = 'excluded' OR method = 'field' THEN 'not-applicable'
                        WHEN application NOT IN ('sheet-overlap','flexible-junction','taped-boards') THEN 'unverified'
                        WHEN method = 'aged' AND days * 86400 > 1.7976931348623157e308 THEN 'unverified'
                        WHEN method = 'unaged' OR (method = 'aged' AND days >= 120) THEN 'info'
                        WHEN method = 'aged' AND days >= 0 THEN 'fail'
                        ELSE 'unverified' END FROM fields
        """, (source, application, method, float(days) if days else None)).fetchone()[0]
        assert output == result == expected, (row, output, result)
    print(f'Production Rust and SQLite agree on {len(cases)} independent bond test scope and duration cases.')
finally:
    generated.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
