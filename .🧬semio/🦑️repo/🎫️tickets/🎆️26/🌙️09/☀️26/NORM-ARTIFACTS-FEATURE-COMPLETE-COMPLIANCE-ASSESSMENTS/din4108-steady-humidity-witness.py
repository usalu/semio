from pathlib import Path
import math
import sqlite3
import subprocess
import sys

ticket = Path(__file__).resolve().parent
branch = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🍂️part-8')
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
source = generated / 'din4108-steady-humidity.rs'
binary = generated / 'din4108-steady-humidity.exe'
code = (branch / 'steady-humidity.rs').read_text()
kernel = code[code.index('fn assess('):code.index('pub(super) fn evaluate')]
runner = r'''
fn main() {
    for row in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let n = |index: usize| c[index].parse::<f64>().unwrap_or(f64::NAN);
        let result = assess(c[0], n(1), n(2), n(3));
        match result {
            Some((limit, exceeds)) => println!("{limit}\t{}", if exceeds { "warning" } else { "info" }),
            None => println!("\tunverified"),
        }
    }
}
'''
try:
    source.write_text(kernel + runner)
    compiler = sys.argv[1:] or ['repo', 'tools', 'exec', '--light', 'rustc', '--']
    subprocess.run(compiler + ['--edition', '2021', str(source), '-o', str(binary)], check=True)
    file = branch / 'steady-humidity.tsv'
    actual = subprocess.check_output([str(binary), str(file)], text=True).splitlines()
    cases = file.read_text().splitlines()[1:]
    db = sqlite3.connect(':memory:')
    assert len(cases) == len(actual)
    for row, output in zip(cases, actual):
        ref, air, surface, rh, expected = row.split('\t')
        numbers = tuple(float(item) if item else None for item in (air, surface, rh))
        limit, status = db.execute("""
            WITH evidence AS (SELECT ? AS source, ? AS air, ? AS surface, ? AS humidity),
            limits AS (SELECT humidity,
                       CASE WHEN trim(source) <> '' AND air >= 0 AND surface >= 0 AND humidity BETWEEN 0 AND 100
                            THEN MIN(100, 80 * exp(8.02 * ln((109.8 + surface) / (109.8 + air)))) END AS boundary
                       FROM evidence)
            SELECT boundary, CASE WHEN boundary IS NULL THEN 'unverified'
                                  WHEN humidity > boundary THEN 'warning' ELSE 'info' END FROM limits
        """, (ref, *numbers)).fetchone()
        rust_limit, rust_status = output.split('\t')
        assert rust_status == status == expected, (row, output, status)
        if limit is None:
            assert rust_limit == ''
        else:
            assert math.isclose(float(rust_limit), limit, abs_tol=1e-10), (row, output, limit)
    print(f'Production Rust steady humidity and SQLite agree on {len(cases)} independent boundary and evidence cases.')
finally:
    source.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
