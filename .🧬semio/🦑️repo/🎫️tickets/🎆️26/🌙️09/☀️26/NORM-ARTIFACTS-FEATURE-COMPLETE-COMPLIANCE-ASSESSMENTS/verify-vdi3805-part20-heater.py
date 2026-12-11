"""🔥 Compare actual Part 20 heater dispatch with independent SQLite rules."""
import csv, math, sqlite3, subprocess, tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'; ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'; fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part20-supplementary-heater.tsv'
program='''#[path="SOURCE"] mod corrections;
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let mut v=vec![String::new();r[3].parse().unwrap()];v[0]=r[1].into();v[1]="1".into();for edit in r[4].split(';').filter(|s|!s.is_empty()){let (p,x)=edit.split_once('=').unwrap();v[p.parse::<usize>().unwrap()-1]=x.into();}let z=corrections::published_record_fields(20,r[1],&v,r[2].parse().unwrap());let outcome=match z{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],outcome);}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi20-heater-',dir=generated) as work:
    p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
    observed=dict(line.split('\t',1) for line in subprocess.check_output([str(p/'check'),str(fixture)],text=True).splitlines())
    db=sqlite3.connect(':memory:');db.executescript('CREATE TABLE fields(pos INTEGER PRIMARY KEY, value TEXT); CREATE TABLE allowed(pos INTEGER, value INTEGER);')
    for pos,values in [(4,[1,2]),(12,[1,2]),(13,[1,2,3])]:db.executemany('INSERT INTO allowed VALUES (?,?)',[(pos,v) for v in values])
    def finite(s):
        try:return int(math.isfinite(float(s)))
        except ValueError:return 0
    def integer(s):
        try:
            if not s or s.strip('+-').isdigit() is False:return 0
            return int(-2147483648<=int(s)<=2147483647)
        except ValueError:return 0
    db.create_function('finite',1,finite);db.create_function('integer_value',1,integer)
    rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
    for row in rows:
        fields={1:row['family'],2:'1'}
        for edit in filter(None,row['edits'].split(';')):
            pos,value=edit.split('=',1);fields[int(pos)]=value.strip()
        db.execute('DELETE FROM fields');db.executemany('INSERT INTO fields VALUES (?,?)',fields.items())
        bad=[r[0] for r in db.execute('''SELECT pos FROM fields f WHERE (pos=2 AND (NOT integer_value(value) OR CAST(value AS INTEGER) NOT BETWEEN 1 AND 999)) OR (pos IN (4,12,13) AND value<>'' AND (NOT integer_value(value) OR NOT EXISTS (SELECT 1 FROM allowed a WHERE a.pos=f.pos AND a.value=CAST(f.value AS INTEGER)))) OR (pos IN (3,5,7,8) AND value<>'' AND (NOT finite(value) OR (pos=5 AND EXISTS (SELECT 1 FROM fields x WHERE x.pos=4 AND integer_value(x.value) AND CAST(x.value AS INTEGER)=1)))) OR (pos IN (9,10) AND value<>'' AND NOT integer_value(value)) ORDER BY pos''')]
        expected='scope' if int(row['date'])<201901 else ','.join(map(str,bad)) or '-'
        assert expected==row['expected']==observed[row['case']],(row,expected,observed[row['case']])
print(f'Actual Rust Part 20 dispatcher and SQLite agree on {len(rows)} heater vectors')
