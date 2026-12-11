"""🧱 Compare the production cladding rule with an independent SQLite decision."""
import csv
import json
from pathlib import Path
import sqlite3
import subprocess
import sys

base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📇️catalogue')
with (base / 'masonry-cladding.tsv').open() as stream:
    cases = list(csv.DictReader(stream, delimiter='\t'))
db = sqlite3.connect(':memory:')
rust = ['''extern crate self as semio_s_plugin_norm_compliance;
pub mod design_case { use std::collections::HashMap; #[derive(Default)] pub struct CaseValues { pub texts: HashMap<String,String>, pub numbers: HashMap<String,f64> } }
#[path = "''', str((base / 'masonry-cladding.rs').resolve()), '''"] mod production;
fn main() {\n''']
for case in cases:
    joint = float(case['joint']) if case['joint'] else None
    opening = float(case['opening']) if case['opening'] else None
    result = db.execute("""select case when ? != 'confirmed' or length(trim(?)) = 0 then null when ? = 'mortared' and ? between 0 and 100 then ? >= 5 when ? = 'one-sided' and ? = 100 then 1 else null end""", (case['basis'],case['evidence'],case['route'],joint,joint,case['route'],opening)).fetchone()[0]
    expected = None if case['expected']=='unknown' else case['expected']=='true'
    assert (None if result is None else bool(result)) == expected, case
    rust.append('{ let mut v = design_case::CaseValues::default();\n')
    for key in ('basis','evidence','route'):
        rust.append(f'v.texts.insert({json.dumps("masonry_cladding_"+key)}.into(), {json.dumps(case[key])}.into());\n')
    for key, value in (('joint',joint),('opening',opening)):
        if value is not None: rust.append(f'v.numbers.insert({json.dumps("masonry_cladding_"+key)}.into(), {value!r});\n')
    rust.append(f'assert_eq!(production::assess(&v), {"None" if expected is None else "Some("+str(expected).lower()+")"}, {json.dumps(case["id"])}); }}\n')
rust.append(f'println!("Production Rust and SQLite agree on {len(cases)} masonry-cladding cases."); }}\n')
out = Path(__file__).parent / '🗑️generated' / 'masonry-cladding'
out.mkdir(parents=True, exist_ok=True)
path = out / 'main.rs'
path.write_text(''.join(rust))
subprocess.run([sys.argv[1], '--edition=2021', str(path), '-o', str(out / 'witness')], check=True)
subprocess.run([str(out / 'witness')], check=True)
