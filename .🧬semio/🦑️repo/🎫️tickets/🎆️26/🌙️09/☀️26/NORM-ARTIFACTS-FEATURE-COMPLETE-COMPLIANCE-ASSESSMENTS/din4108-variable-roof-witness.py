from pathlib import Path
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

ticket = Path(__file__).resolve().parent
branch = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases')
output = ticket / '🗑️generated'
output.mkdir(exist_ok=True)
generated = output / 'din4108-variable-roof.rs'
binary = output / 'din4108-variable-roof.exe'
source = (branch / '🦀️.rs').read_text(encoding='utf-8')
kernel = source[source.index('pub fn variable_roof_limits'):source.index('/// 🪶 Applicability and result')]
runner = r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let num = |index: usize| c[index].parse::<f64>().unwrap_or(f64::NAN);
        let checks = variable_roof_limits(c[0], num(1), num(2), num(3), num(4), num(5), num(6));
        let statuses = checks.into_iter().enumerate().map(|(index, check)| match check {
            Some(true) => "pass", Some(false) => "fail", None if index == 2 && c[0] != "11" => "-",
            None => "unverified",
        }).collect::<Vec<_>>();
        println!("{}", statuses.join("\t"));
    }
}
'''
try:
    generated.write_text(kernel + runner, encoding="utf-8")
    compiler = witness_compiler(sys.argv[1:])
    subprocess.run(compiler + ['--edition', '2021', str(generated), '-o', str(binary)], check=True)
    file = branch / 'variable-roof-sd.tsv'
    actual = subprocess.check_output([str(binary), str(file)], text=True).splitlines()
    cases = file.read_text(encoding='utf-8').splitlines()[1:]
    db = sqlite3.connect(':memory:')
    db.executescript("""
        CREATE TABLE limits(figure,wmax,dmin,dmax);
        INSERT INTO limits VALUES ('8',1.0,4.0,NULL),('11',0.5,2.0,10.0),('14',1.0,4.0,NULL);
    """)
    assert len(cases) == len(actual)
    for row, output in zip(cases, actual):
        figure, *c = row.split('\t')
        measurements = tuple(float(item) if item else None for item in c[:6])
        actual_database = db.execute("""
            WITH evidence(figure,wh,w,dH,d,room,total) AS (VALUES (?,?,?,?,?,?,?))
            SELECT CASE WHEN wh BETWEEN 88 AND 92 AND w >= 0 AND wmax IS NOT NULL
                        THEN IIF(w <= wmax,'pass','fail') ELSE 'unverified' END,
                   CASE WHEN dh BETWEEN 23 AND 27 AND d >= 0 AND dmin IS NOT NULL
                        THEN IIF(d >= dmin AND (dmax IS NULL OR d <= dmax),'pass','fail') ELSE 'unverified' END,
                   CASE WHEN evidence.figure <> '11' THEN '-'
                        WHEN total > 0 AND room BETWEEN 0 AND total
                        THEN IIF(ROUND(room / total, 14) <= 0.20,'pass','fail') ELSE 'unverified' END
            FROM evidence LEFT JOIN limits ON evidence.figure = limits.figure
        """, (figure, *measurements)).fetchone()
        assert tuple(output.split('\t')) == actual_database == tuple(c[6:]), (row, output, actual_database)
    print(f'Production Rust and SQLite agree on {len(cases)} variable roof cases and their independent checks.')
finally:
    generated.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
