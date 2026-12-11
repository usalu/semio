from pathlib import Path
from tempfile import TemporaryDirectory
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any") / "🧬️schema/💡️inferences/⚖️checks/🧱️part-2-minimum-insulation/📋️scope"
fixture = branch / "🧪️tests/junction-location.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
source = (branch / "🌉️junction/🦀️.rs").read_text(encoding='utf-8')
start = source.index("#[derive(Clone, Copy, PartialEq, Eq)]")
end = source.index("fn measurement(", start)
program = source[start:end] + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let status = |r| match r {
        ReferenceRoute::Compare => "compare", ReferenceRoute::Exempt => "exempt",
        ReferenceRoute::Unverified => "unverified",
    };
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        println!("{}\t{}", status(reference_route(c[0], c[1], true)), status(reference_route(c[0], c[1], false)));
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "junction-location.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
db.executescript("""
    CREATE TABLE scope(location,method,result);
    INSERT INTO scope VALUES ('construction','factor','compare'),('construction','temperature','compare'),
                             ('window-interface','factor','compare'),('window',NULL,'exempt');
""")
for (location, method, expected), observed in zip(rows, actual):
    oracle = db.execute("""
        WITH e(location,method) AS (VALUES (?,?))
        SELECT COALESCE(s.result,'unverified') FROM e
        LEFT JOIN scope s ON s.location=e.location AND (s.method=e.method OR s.method IS NULL)
    """, (location, method)).fetchone()[0]
    assert tuple(observed.split("\t")) == (oracle, "unverified"), (location, method, observed, oracle)
    assert oracle == expected
print(f"Production Rust and SQLite agree on {len(rows)} junction locations, with and without documented applicability.")
