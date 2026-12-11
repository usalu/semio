"""🚰 Compare actual Part 4 correction dispatch with independent SQLite rules."""
import csv, math, sqlite3, subprocess, tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket=Path(__file__).parent
source=root/'🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture=root/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part04-pump-cover.tsv'
program='''#[path="SOURCE"] mod corrections;
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let mut v=vec![String::new();r[3].parse().unwrap()];v[0]=r[1].into();v[1]="1".into();for edit in r[4].split(';').filter(|s|!s.is_empty()){let (p,x)=edit.split_once('=').unwrap();v[p.parse::<usize>().unwrap()-1]=x.into();}let z=corrections::published_record_fields(4,r[1],&v,r[2].parse().unwrap());let outcome=match z{None=>"scope".into(),Some(v) if v.invalid.is_empty()=>"-".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",r[0],outcome);}}'''.replace('SOURCE',str(source))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi04-cover-',dir=generated) as work:
    p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
    observed=dict(line.split('\t',1) for line in subprocess.check_output([str(p/'check'),str(fixture)],text=True).splitlines())
    db=sqlite3.connect(':memory:');db.executescript('CREATE TABLE fields(pos INTEGER PRIMARY KEY, value TEXT); CREATE TABLE allowed(pos INTEGER, value TEXT);')
    for pos,values in [(3,range(8)),(4,range(8)),(6,[0,1,2,3,4,5,99]),(8,[1,2]),(9,[1,2,3])]:db.executemany('INSERT INTO allowed VALUES (?,?)',[(pos,str(v)) for v in values])
    def finite(s):
        try:return int(math.isfinite(float(s)))
        except ValueError:return 0
    db.create_function('finite',1,finite)
    rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
    for row in rows:
        fields={1:row['family'],2:'1'}
        for edit in filter(None,row['edits'].split(';')):
            pos,value=edit.split('=',1);fields[int(pos)]=value.strip()
        db.execute('DELETE FROM fields');db.executemany('INSERT INTO fields VALUES (?,?)',fields.items())
        bad=[r[0] for r in db.execute('''SELECT pos FROM fields f WHERE (pos=2 AND (value='' OR value GLOB '*[^0-9]*' OR CAST(value AS INTEGER) NOT BETWEEN 1 AND 2147483647)) OR (pos IN (3,4,6,8,9) AND value<>'' AND NOT EXISTS (SELECT 1 FROM allowed a WHERE a.pos=f.pos AND a.value=f.value)) OR (pos=10 AND value<>'' AND NOT finite(value)) UNION SELECT 7 WHERE EXISTS (SELECT 1 FROM fields WHERE pos=6 AND value='99') AND NOT EXISTS (SELECT 1 FROM fields WHERE pos=7 AND value<>'') ORDER BY pos''')]
        expected='scope' if int(row['date'])<202207 else ','.join(map(str,bad)) or '-'
        assert expected==row['expected']==observed[row['case']],(row,expected,observed[row['case']])
print(f'Actual Rust Part 4 dispatcher and SQLite agree on {len(rows)} cover vectors')
