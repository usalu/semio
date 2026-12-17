import csv
import sqlite3
import subprocess
import sys
from pathlib import Path

root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
source = root / '🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture = root / '🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part04-pump-shaft.tsv'
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
program = r'''#[path = "SOURCE"] mod corrected;
fn main(){let input=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in input.lines().skip(1).filter(|line|line.starts_with("shaft-")){let row:Vec<_>=line.split('\t').collect();let mut fields=vec![String::new();row[3].parse().unwrap()];fields[0]=row[1].into();fields[1]="1".into();for edit in row[4].split(';').filter(|edit|!edit.is_empty()){let(position,value)=edit.split_once('=').unwrap();fields[position.parse::<usize>().unwrap()-1]=value.into();}let result=corrected::published_record_fields(4,row[1],&fields,row[2].parse().unwrap());let result=result.map(|mut r|{corrected::apply_part4_material_description(&mut r,4,row[1],&fields,row[2].parse().unwrap(),std::env::args().nth(2).unwrap()=="current");r});let out=result.map_or_else(||"scope".to_string(),|r|if r.invalid.is_empty(){"-".into()}else{r.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")});println!("{}\t{}",row[0],out);}}'''.replace('SOURCE', str(source).replace('\\', '/'))
(generated / 'vdi04-witness.rs').write_text(program)
binary = generated / ('vdi04-witness.exe' if sys.platform == 'win32' else 'vdi04-witness')
subprocess.run(['repo', 'tools', 'exec', 'rustc', '--', '--edition=2021', '-Awarnings', str(generated / 'vdi04-witness.rs'), '-o', str(binary)], check=True)
actual = dict(line.split('\t', 1) for line in subprocess.check_output([str(binary), str(fixture), "current"], text=True).splitlines())
db = sqlite3.connect(':memory:')
rows = list(csv.DictReader(fixture.open(), delimiter='\t'))
for row in rows:
    if not row['case'].startswith(('shaft-plastic-', 'shaft-concrete-', 'shaft-custom-', 'shaft-unknown-', 'shaft-invalid-')):
        continue
    fields = dict(edit.split('=', 1) for edit in row['edits'].split(';') if edit)
    material, description = fields.get('5', ''), fields.get('6', '').strip()
    oracle = db.execute("SELECT CASE WHEN ? < 202207 THEN 'scope' WHEN ? <> '' AND ? NOT IN ('1','2','99') THEN '5' WHEN ? = '99' AND ? = '' THEN '6' WHEN ? IN ('1','2') AND ? <> '' THEN '6' ELSE '-' END", (int(row['date']), material, material, material, description, material, description)).fetchone()[0]
    assert oracle == row['expected'] == actual[row['case']], (row, oracle, actual[row['case']])
print('Production Rust and SQLite agree on dated material cases')

for profile in ("legacy", "none"):
    observed = dict(line.split("\t", 1) for line in subprocess.check_output([str(binary), str(fixture), profile], text=True).splitlines())
    for case in ("shaft-plastic-described", "shaft-concrete-described"):
        oracle = db.execute("SELECT CASE WHEN ? = 1 THEN \"6\" ELSE \"-\" END", (profile == "current",)).fetchone()[0]
        assert observed[case] == oracle, (profile, case, observed[case], oracle)
print("Production Rust and SQLite agree on non-current edition scope")
