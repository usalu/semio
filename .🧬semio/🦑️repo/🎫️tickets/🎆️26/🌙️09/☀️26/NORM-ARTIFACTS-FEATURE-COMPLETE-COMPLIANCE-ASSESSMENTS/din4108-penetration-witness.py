from pathlib import Path
import sqlite3
import subprocess
import sys

ticket = Path(__file__).resolve().parent
branch = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🌬️part-7') / '🔌️penetration'
output = ticket / '🗑️generated'
output.mkdir(exist_ok=True)
generated = output / 'din4108-penetration.rs'
binary = output / 'din4108-penetration.exe'
source = (branch / '🦀️.rs').read_text()
kernel = source[source.index('fn working_clearance('):source.index('fn status(')]
runner = r'''
fn main() {
    let fixture = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in fixture.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let status = |v| match v { Some(true) => "pass", Some(false) => "fail", None => "unverified" };
        let number = |index: usize| c[index].parse::<f64>().unwrap_or(f64::NAN);
        println!("{}\t{}", status(working_clearance(c[0], c[1], c[2], number(3), number(4))), status(installed_seal(c[0], c[5], c[6])));
    }
}
'''
try:
    generated.write_text(kernel + runner)
    compiler = sys.argv[1:] or ['repo', 'tools', 'exec', '--light', 'rustc', '--']
    subprocess.run(compiler + ['--edition', '2021', str(generated), '-o', str(binary)], check=True)
    file = branch / '🧪️cases.tsv'
    actual = subprocess.check_output([str(binary), str(file)], text=True).splitlines()
    cases = file.read_text().splitlines()[1:]
    db = sqlite3.connect(':memory:')
    assert len(cases) == len(actual)
    for row, output in zip(cases, actual):
        detail, plan, product, available, required, inspection, finding, expected_plan, expected_seal = row.split('\t')
        measurements = tuple(float(item) if item else None for item in (available, required))
        expected = db.execute("""
            WITH fields AS (SELECT ? AS detail, ? AS plan, ? AS product, ? AS available,
                                   ? AS required, ? AS inspection, ? AS finding)
            SELECT CASE WHEN trim(detail) <> '' AND trim(plan) <> '' AND trim(product) <> ''
                             AND available >= 0 AND required > 0
                        THEN IIF(available >= required, 'pass', 'fail') ELSE 'unverified' END,
                   CASE WHEN trim(detail) <> '' AND trim(inspection) <> ''
                        THEN CASE finding WHEN 'complete' THEN 'pass' WHEN 'incomplete' THEN 'fail' ELSE 'unverified' END
                        ELSE 'unverified' END
            FROM fields
        """, (detail, plan, product, *measurements, inspection, finding)).fetchone()
        assert tuple(output.split('\t')) == expected == (expected_plan, expected_seal), (row, output, expected)
    print(f'Production Rust and SQLite agree on {len(cases)} independent penetration plans and installed-seal cases.')
finally:
    generated.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
