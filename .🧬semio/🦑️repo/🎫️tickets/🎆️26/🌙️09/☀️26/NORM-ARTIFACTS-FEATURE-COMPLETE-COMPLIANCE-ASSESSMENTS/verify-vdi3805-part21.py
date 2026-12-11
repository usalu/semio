# 🚽 Compare the production Rust dispatcher with an independent SQLite interpretation.
import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket = Path(__file__).parent
gen = ticket / '🗑️generated/vdi-part21'
gen.mkdir(parents=True, exist_ok=True)
source = root / '🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture = root / '🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part21-corrected-fields.tsv'
program = '''#[path="SOURCE"] mod corrections;
fn main(){let file=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in file.lines().skip(1){let row:Vec<_>=line.split('\\t').collect();let mut fields=vec![String::new();row[3].parse().unwrap()];fields[0]=row[1].into();fields[1]="1".into();for edit in row[4].split(';').filter(|s|!s.is_empty()){let (pos,value)=edit.split_once('=').unwrap();fields[pos.parse::<usize>().unwrap()-1]=value.into();}let result=corrections::published_record_fields(21,row[1],&fields,row[2].parse().unwrap());let outcome=match result{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",row[0],outcome);}}'''.replace('SOURCE', str(source))
(gen / 'witness.rs').write_text(program)
subprocess.run([sys.argv[1], '--edition=2021', str(gen / 'witness.rs'), '-o', str(gen / 'witness')], check=True)
actual = dict(line.split('\t', 1) for line in subprocess.check_output([str(gen / 'witness'), str(fixture)], text=True).splitlines())
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE sample (name TEXT, family TEXT, date INTEGER, n INTEGER, f2 TEXT, f11 TEXT, f18 TEXT, f28 TEXT, f49 TEXT, f50 TEXT, expected TEXT) STRICT')
with fixture.open() as stream:
    for row in csv.DictReader(stream, delimiter='\t'):
        fields = [''] * int(row['count'])
        fields[0], fields[1] = row['family'], '1'
        for edit in filter(None, row['edits'].split(';')):
            pos, value = edit.split('=', 1)
            fields[int(pos)-1] = value.strip()
        fields += [''] * 50
        db.execute('INSERT INTO sample VALUES (?,?,?,?,?,?,?,?,?,?,?)', (row['case'], row['family'], int(row['date']), int(row['count']), *(fields[i-1] for i in (2,11,18,28,49,50)), row['expected']))
query = '''SELECT name, expected, CASE
WHEN date < 202009 OR family NOT IN ('200','700') THEN 'scope'
WHEN family='200' AND n<>2 AND (f2='' OR f2 GLOB '*[^0-9]*') THEN 'scope'
WHEN family='200' THEN CASE WHEN f2<>'' AND f2 NOT GLOB '*[^0-9]*' AND (CAST(f2 AS INTEGER) BETWEEN 1 AND 5 OR CAST(f2 AS INTEGER) BETWEEN 100 AND 999) THEN '-' ELSE '2' END
ELSE coalesce(nullif(trim(
(CASE WHEN f2='' OR f2 GLOB '*[^0-9]*' OR CAST(f2 AS INTEGER) NOT BETWEEN 1 AND 99999 THEN '2,' ELSE '' END) ||
(CASE WHEN date>=202107 AND f11<>'' AND f11 NOT IN ('0','1','2') THEN '11,' ELSE '' END) ||
(CASE WHEN date>=202107 AND f18<>'' AND f18 NOT IN ('0','1','2') THEN '18,' ELSE '' END) ||
(CASE WHEN date>=202107 AND f28<>'' AND f28 NOT IN ('1','2','3','4','5') THEN '28,' ELSE '' END) ||
(CASE WHEN f49<>'' AND (NOT json_valid('['||f49||']') OR CAST(f49 AS REAL)<=0) THEN '49,' ELSE '' END) ||
(CASE WHEN date>=202107 AND f50<>'' AND f50 NOT IN ('0','1') THEN '50,' ELSE '' END), ','),''), '-') END FROM sample'''
for name, expected, witness in db.execute(query):
    assert expected == witness == actual[name], (name, expected, witness, actual[name])
print(f'Production Rust and SQLite agree on {len(actual)} Part 21 vectors')
