"""🧱 Compare actual Table 6 wall example selection with independent SQLite."""
from pathlib import Path
import json, sqlite3, subprocess, sys
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/🌧️rain'
s=(base/'🦀️.rs').read_text();code=s[s.index('fn wall_example('):s.index('impl CaseCatalogue for RainCases')];rows=json.loads((base/'🧪️tests/wall-cases.json').read_text());q=lambda x:json.dumps(x,ensure_ascii=False)
out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True)
program=[]
for row in rows:
 h='f64::NAN' if row['thickness'] is None else row['thickness']+'_f64'
 program.append('println!("{}",wall_example(%s,%s,%s,%s,%s));'%(q(row['group']),q(row['wall']),h,q(row['plaster']),q(row['evidence'])))
src=out/'din-rain-wall.rs';src.write_text(code+'\nfn main(){'+''.join(program)+'}')
subprocess.run([sys.argv[1],'--edition=2021',str(src),'-o',str(out/'din-rain-wall')],check=True)
actual=subprocess.check_output([out/'din-rain-wall'],text=True).splitlines();db=sqlite3.connect(':memory:')
db.executescript("create table examples(group_id text,wall text,thickness integer);insert into examples values('I','single',310),('II','single',375),('III','double',null);")
for row,result in zip(rows,actual):
 result_sql=db.execute('''select exists(select 1 from examples where group_id=? and wall=? and (thickness is null or thickness=?) and ?='present' and trim(?)<>'')''',(row['group'],row['wall'],row['thickness'],row['plaster'],row['evidence'])).fetchone()[0]
 assert (result=='true')==bool(result_sql)==(row['status']=='Info'),row['id']
assert len(actual)==len(rows)
print(f'{len(rows)} production Table 6 wall selections agree with independent SQLite')
host=(Path(__file__).parent/'din4108-witness-host.rs').read_text().replace('pub fn new(_:&str,_:&str)->Self{Self}', 'pub fn new(_:impl Into<String>,_:impl Into<String>)->Self{Self}').replace('  pub const fn scope(mut self,scope:', '  pub const fn example_text(self,_:&str)->Self{self}\n  pub const fn scope(mut self,scope:')
checks=[]
for row in rows:
 vals=[]
 for field,key in [('group','rain_wall_group'),('wall','rain_wall_type'),('plaster','rain_wall_plaster'),('evidence','rain_wall_evidence')]:vals.append('c.values.texts.insert(%s.into(),%s.into());'%(q(key),q(row[field])))
 if row['thickness'] is not None:vals.append('c.values.numbers.insert("rain_wall_thickness".into(),%s_f64);'%row['thickness'])
 checks.append('{let e=rain::RainCases::entries().into_iter().find(|e|e.id=="DINA-26").unwrap();let mut c=rain::RainCases::new_document_case(&e,"test");%s println!("{:?}",rain::RainCases::evaluate(&e,AnnexChoice::De,&c)[0].status);}'%''.join(vals))
src=out/'din-rain-wall-report.rs';src.write_text(host+'\n#[path='+q(str(base/'🦀️.rs'))+'] mod rain;\nuse design_case::CaseCatalogue;fn main(){'+''.join(checks)+'}')
subprocess.run([sys.argv[1],'-Awarnings','--edition=2021',str(src),'-o',str(out/'din-rain-wall-report')],check=True)
actual=subprocess.check_output([out/'din-rain-wall-report'],text=True).splitlines();assert actual==[row['status'] for row in rows],actual
print(f'{len(rows)} production wall-example reports retain informational status')
