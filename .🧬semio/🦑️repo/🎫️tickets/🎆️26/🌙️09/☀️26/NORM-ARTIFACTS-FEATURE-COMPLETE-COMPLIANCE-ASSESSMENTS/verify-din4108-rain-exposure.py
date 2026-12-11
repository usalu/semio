"""🌦️ Compare actual exposure selection against a SQLite reference."""
from pathlib import Path
import json, sqlite3, subprocess, sys
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/🌧️rain'
s=(base/'🦀️.rs').read_text();code=s[s.index('fn exposure('):s.index('impl CaseCatalogue for RainCases')];rows=json.loads((base/'🧪️tests/exposure-cases.json').read_text());q=lambda x:json.dumps(x,ensure_ascii=False)
out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True)
program=[]
for row in rows:
 args=','.join(q(row[key]) for key in ['primary','second','mapRef','site','siteRef','local','localRef'])
 program.append('println!("{:?}",exposure(%s).map(|(group,_)|group));'%args)
src=out/'din-rain-exposure.rs';src.write_text(code+'\nfn main(){'+''.join(program)+'}')
subprocess.run([sys.argv[1],'--edition=2021',str(src),'-o',str(out/'din-rain-exposure')],check=True)
actual=subprocess.check_output([out/'din-rain-exposure'],text=True).splitlines();db=sqlite3.connect(':memory:')
for row,result in zip(rows,actual):
 values=[row[k] for k in ['primary','second','mapRef','site','siteRef','local','localRef']]
 reference=db.execute('''with input(p,s,m,site,sr,l,lr) as (values(?,?,?,?,?,?,?)), mapped as (select *,case p when 'I' then 1 when 'II' then 2 when 'III' then 3 end a, case s when 'none' then case p when 'I' then 1 when 'II' then 2 when 'III' then 3 end when 'I' then 1 when 'II' then 2 when 'III' then 3 end b, case l when 'I' then 1 when 'II' then 2 when 'III' then 3 end adjustment from input), base as (select *, case site when 'ordinary' then max(a,b) when 'exposed' then min(3,max(a,b)+1) end n from mapped) select case when trim(m)='' or trim(sr)='' or a is null or b is null or n is null then null when l='none' then n when adjustment is null then null when adjustment<>n and trim(lr)='' then null else adjustment end from base''',values).fetchone()[0]
 parsed=None if result=='None' else int(result[5:-1])
 assert parsed==reference==row['group'],(row['id'],parsed,reference,row['group'])
assert len(actual)==len(rows)
print(f'{len(rows)} production exposure selections agree with independent SQLite')
host=(Path(__file__).parent/'din4108-witness-host.rs').read_text().replace('pub fn new(_:&str,_:&str)->Self{Self}', 'pub fn new(_:impl Into<String>,_:impl Into<String>)->Self{Self}').replace('  pub const fn scope(mut self,scope:', '  pub const fn example_text(self,_:&str)->Self{self}\n  pub const fn scope(mut self,scope:')
checks=[]
for row in rows:
 values=[]
 for field,key in [('primary','rain_map_primary'),('second','rain_map_second'),('mapRef','rain_map_reference'),('site','rain_site'),('siteRef','rain_site_reference'),('local','rain_local_group'),('localRef','rain_local_reference')]:
  values.append('c.values.texts.insert(%s.into(),%s.into());'%(q(key),q(row[field])))
 checks.append('{let e=rain::RainCases::entries().into_iter().find(|e|e.id=="DINA-23").unwrap();let mut c=rain::RainCases::new_document_case(&e,"test");%s println!("{:?}",rain::RainCases::evaluate(&e,AnnexChoice::De,&c)[0].status);}'%''.join(values))
src=out/'din-rain-exposure-report.rs';src.write_text(host+'\n#[path='+q(str(base/'🦀️.rs'))+'] mod rain;\nuse design_case::CaseCatalogue;fn main(){'+''.join(checks)+'}')
subprocess.run([sys.argv[1],'-Awarnings','--edition=2021',str(src),'-o',str(out/'din-rain-exposure-report')],check=True)
actual=subprocess.check_output([out/'din-rain-exposure-report'],text=True).splitlines()
assert actual==['UnverifiedBasis' if row['group'] is None else 'Info' for row in rows],actual
print(f'{len(rows)} production exposure reports retain informational status')
