# 🚽 Compare the production Rust dispatcher with an independent SQLite interpretation.
import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket = Path(__file__).parent
gen = ticket / '🗑️generated/vdi-part04-shaft'
gen.mkdir(parents=True, exist_ok=True)
source = root / '🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture = root / '🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part04-pump-shaft.tsv'
program = '''#[path="SOURCE"] mod corrections;
fn main(){let file=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in file.lines().skip(1){let row:Vec<_>=line.split('\\t').collect();let mut fields=vec![String::new();row[3].parse().unwrap()];fields[0]=row[1].into();fields[1]="1".into();for edit in row[4].split(';').filter(|s|!s.is_empty()){let (pos,value)=edit.split_once('=').unwrap();fields[pos.parse::<usize>().unwrap()-1]=value.into();}let result=corrections::published_record_fields(4,row[1],&fields,row[2].parse().unwrap());let outcome=match result{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",row[0],outcome);}}'''.replace('SOURCE', str(source))
(gen / 'witness.rs').write_text(program)
subprocess.run([sys.argv[1], '--edition=2021', str(gen / 'witness.rs'), '-o', str(gen / 'witness')], check=True)
actual = dict(line.split('\t', 1) for line in subprocess.check_output([str(gen / 'witness'), str(fixture)], text=True).splitlines())
db = sqlite3.connect(':memory:')
db.executescript("""CREATE TABLE sample (name TEXT, family TEXT, date INTEGER, expected TEXT); CREATE TABLE field (name TEXT, pos INTEGER, value TEXT); CREATE TABLE rules (family TEXT, pos INTEGER, since INTEGER, kind TEXT, allowed TEXT);""")
rules = {
 '710.04': [(3,202207,'codes','1,2'),(4,202207,'codes','0,1'),(5,202207,'codes','1,2,99'),(7,202207,'integer',''),(8,202207,'codes','1,2'),(9,202207,'codes','0,1'),(10,202207,'codes','0,1'),(12,202207,'codes','0,1,2'),(15,202207,'codes','0,1'),(20,202207,'codes','0,1')] + [(n,202207,'numeric','') for n in (11,13,14,16,17,18,19,21)],
 '710.01': [(n,202108,'numeric','') for n in (3,4,29,30)] + [(n,202207,'numeric','') for n in (6,13,14,15,16,17,32,33,34,35,36)] + [(n,202207,'codes',v) for n,v in [(5,'0,1'),(7,'S1,S2,S3,S6,S9'),(9,'1,2,3,4'),(10,'1,2'),(11,'1,2,3'),(12,'1,2'),(18,'0,1,2'),(19,'1,2,3,4,5,6,7,99'),(21,'0,1'),(22,'0,1,2,3,4'),(23,'0,1,2'),(24,'0,1,2'),(25,'0,1,2,3,99'),(27,'0,1,2'),(28,'0,1'),(31,'0,1,2')]]}
for family, definitions in rules.items(): db.executemany('INSERT INTO rules VALUES (?,?,?,?,?)', [(family,*r) for r in definitions])
with fixture.open() as stream:
    for row in csv.DictReader(stream,delimiter='\t'):
        db.execute('INSERT INTO sample VALUES (?,?,?,?)',(row['case'],row['family'],int(row['date']),row['expected']))
        fields={1:row['family'],2:'1'}
        for edit in filter(None,row['edits'].split(';')):
            pos,value=edit.split('=',1);fields[int(pos)]=value.strip()
        db.executemany('INSERT INTO field VALUES (?,?,?)', [(row['case'],pos,value) for pos,value in fields.items()])
query="""WITH invalid AS (
SELECT s.name, 2 AS pos FROM sample s JOIN field f ON f.name=s.name AND f.pos=2 WHERE f.value='' OR f.value GLOB '*[^0-9]*' OR CAST(f.value AS INTEGER)<1 OR CAST(f.value AS INTEGER)>CASE s.family WHEN '710.01' THEN 99999 ELSE 2147483647 END
UNION ALL SELECT s.name,r.pos FROM sample s JOIN rules r ON r.family=s.family AND s.date>=r.since JOIN field f ON f.name=s.name AND f.pos=r.pos WHERE f.value<>'' AND CASE r.kind WHEN 'codes' THEN instr(','||r.allowed||',',','||f.value||',')=0 WHEN 'integer' THEN f.value GLOB '*[^0-9]*' ELSE NOT json_valid('['||f.value||']') END
UNION ALL SELECT s.name,6 FROM sample s JOIN field f ON f.name=s.name AND f.pos=5 AND f.value='99' WHERE s.family='710.04' AND NOT EXISTS (SELECT 1 FROM field x WHERE x.name=s.name AND x.pos=6 AND x.value<>'')
UNION ALL SELECT s.name,20 FROM sample s JOIN field f ON f.name=s.name AND f.pos=19 AND f.value='99' WHERE s.family='710.01' AND s.date>=202207 AND NOT EXISTS (SELECT 1 FROM field x WHERE x.name=s.name AND x.pos=20 AND x.value<>'')
UNION ALL SELECT s.name,26 FROM sample s JOIN field f ON f.name=s.name AND f.pos=25 AND f.value='99' WHERE s.family='710.01' AND s.date>=202207 AND NOT EXISTS (SELECT 1 FROM field x WHERE x.name=s.name AND x.pos=26 AND x.value<>'')
), ordered AS (SELECT name,pos FROM invalid ORDER BY name,pos)
SELECT s.name,s.expected,CASE WHEN (s.family='710.01' AND s.date<202108) OR (s.family='710.04' AND s.date<202207) THEN 'scope' ELSE coalesce((SELECT group_concat(pos,',') FROM ordered i WHERE i.name=s.name),'-') END FROM sample s"""
for name,expected,witness in db.execute(query):
    assert expected==witness==actual[name],(name,expected,witness,actual[name])
print(f'Production Rust and SQLite agree on {len(actual)} pump shaft and lifting vectors')
