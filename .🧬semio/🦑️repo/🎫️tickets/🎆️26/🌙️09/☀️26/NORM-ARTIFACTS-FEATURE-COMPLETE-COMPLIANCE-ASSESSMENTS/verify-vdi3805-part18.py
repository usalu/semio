# 🚽 Compare the production Rust dispatcher with an independent SQLite interpretation.
import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket = Path(__file__).parent
gen = ticket / '🗑️generated/vdi-part18'
gen.mkdir(parents=True, exist_ok=True)
source = root / '🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture = root / '🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part18-panel-heating.tsv'
program = '''#[path="SOURCE"] mod corrections;
fn main(){let file=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in file.lines().skip(1){let row:Vec<_>=line.split('\\t').collect();let mut fields=vec![String::new();row[3].parse().unwrap()];fields[0]=row[1].into();fields[1]="1".into();for edit in row[4].split(';').filter(|s|!s.is_empty()){let (pos,value)=edit.split_once('=').unwrap();fields[pos.parse::<usize>().unwrap()-1]=value.into();}let result=corrections::published_record_fields(18,row[1],&fields,row[2].parse().unwrap());let outcome=match result{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",row[0],outcome);}}'''.replace('SOURCE', str(source))
(gen / 'witness.rs').write_text(program)
subprocess.run([sys.argv[1], '--edition=2021', str(gen / 'witness.rs'), '-o', str(gen / 'witness')], check=True)
actual = dict(line.split('\t', 1) for line in subprocess.check_output([str(gen / 'witness'), str(fixture)], text=True).splitlines())
db=sqlite3.connect(':memory:')
db.execute('CREATE TABLE sample (name TEXT, family TEXT, date INTEGER, f2 TEXT, f3 TEXT, f4 TEXT, f11 TEXT, f12 TEXT, f13 TEXT, f16 TEXT, f17 TEXT, expected TEXT) STRICT')
with fixture.open() as stream:
 for row in csv.DictReader(stream,delimiter='\t'):
  fields=['']*int(row['count']);fields[0],fields[1]=row['family'],'1'
  for edit in filter(None,row['edits'].split(';')):
   pos,value=edit.split('=',1);fields[int(pos)-1]=value.strip()
  fields+=['']*17
  db.execute('INSERT INTO sample VALUES (?,?,?,?,?,?,?,?,?,?,?,?)',(row['case'],row['family'],int(row['date']),*(fields[i-1] for i in (2,3,4,11,12,13,16,17)),row['expected']))
query="""SELECT name,expected,CASE
WHEN (family IN ('710.52','710.05') AND date<201904) OR (family='710.09' AND date<201408) OR family NOT IN ('710.52','710.05','710.09') THEN 'scope'
WHEN family='710.52' THEN coalesce(nullif(trim((CASE WHEN f2='' OR f2 GLOB '*[^0-9]*' OR CAST(f2 AS INTEGER) NOT BETWEEN 1 AND 2147483647 THEN '2,' ELSE '' END)||(CASE WHEN f3 NOT IN ('0','1','2','3') THEN '3,' ELSE '' END)||(CASE WHEN f4<>'' AND (f4 GLOB '*[^0-9]*' OR CAST(f4 AS INTEGER)>2147483647) THEN '4,' ELSE '' END),','),''),'-')
WHEN family='710.05' THEN CASE WHEN f16='' AND f17='' THEN 'scope' ELSE coalesce(nullif(trim((CASE WHEN f16<>'' AND NOT json_valid('['||f16||']') THEN '16,' ELSE '' END)||(CASE WHEN f17<>'' AND NOT json_valid('['||f17||']') THEN '17,' ELSE '' END),','),''),'-') END
ELSE coalesce(nullif(trim((CASE WHEN f2='' OR f2 GLOB '*[^0-9]*' OR CAST(f2 AS INTEGER) NOT BETWEEN 1 AND 99999 THEN '2,' ELSE '' END)||(CASE WHEN date>=201611 AND f11<>'' AND NOT json_valid('['||f11||']') THEN '11,' ELSE '' END)||(CASE WHEN date>=201611 AND f12<>'' AND f12 NOT IN ('0','1') THEN '12,' ELSE '' END)||(CASE WHEN date>=201611 AND f13<>'' AND f13 NOT IN ('0','1') THEN '13,' ELSE '' END),','),''),'-') END FROM sample"""
for name,expected,witness in db.execute(query):
 assert expected==witness==actual[name],(name,expected,witness,actual[name])
print(f'Production Rust and SQLite agree on {len(actual)} Part 18 vectors')
