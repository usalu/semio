"""🧪 Compare the production drying-reserve decision with SQLite."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (root / "🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📇️catalogue/🦀️.rs").read_text()
function = source[source.index("fn drying_reserve_case("):source.index("fn ventilated_roof_case(")]
cases = json.loads((root / "🧪️tests/🧫️fixtures/💧reserve/balance.json").read_text())
db = sqlite3.connect(":memory:")
rust = ['''use std::collections::HashMap;
#[derive(Default)] struct CaseValues { texts: HashMap<String, String>, numbers: HashMap<String, f64> }
#[derive(Debug, PartialEq)] enum CheckStatus { Info, UnverifiedBasis, Pass, Fail }
struct LocalizedCopy;
impl LocalizedCopy { fn new(_: impl AsRef<str>, _: impl AsRef<str>) -> Self { Self } }
''', function, "fn main() {\n"]
for row in cases:
    oracle = db.execute("""select case when ? != 'confirmed' or ? not in ('roof','wall') or ? < 0 or ? < 0 or not ((? = 'present' and ? > 0) or (? = 'none' and ? = 0 and length(trim(?)) > 0)) then 'UnverifiedBasis' when round(? - ?, 12) >= case ? when 'roof' then 0.25 else 0.1 end then 'Pass' else 'Fail' end""", (row['basis'], row['panel'], row['mc'], row['mev'], row['condensation'], row['mc'], row['condensation'], row['mc'], row['plane'], row['mev'], row['mc'], row['panel'])).fetchone()[0]
    assert oracle == row['expected'], row
    rust.append('{ let mut values = CaseValues::default();\n')
    for key, value in {'method':'balance', 'element':'panel', 'justification':'documented annual calculation', **{k: row[k] for k in ('basis','panel','condensation','plane')}}.items():
        rust.append(f'values.texts.insert({json.dumps("reserve_"+key)}.into(), {json.dumps(value)}.into());\n')
    for key in ('mc','mev'):
        rust.append(f'values.numbers.insert({json.dumps("reserve_"+key)}.into(), {float(row[key])!r});\n')
    rust.append(f'assert_eq!(drying_reserve_case(&values).0, CheckStatus::{oracle}, {json.dumps(row["id"])}); }}\n')
rust.append(f'println!("Production Rust and SQLite agree on {len(cases)} annual balance cases."); }}\n')
out = Path(__file__).parent / "🗑️generated" / "reserve-balance"
out.mkdir(parents=True, exist_ok=True)
path = out / "main.rs"
path.write_text(''.join(rust))
subprocess.run([sys.argv[1], str(path), '-o', str(out / 'witness')], check=True)
subprocess.run([str(out / 'witness')], check=True)
