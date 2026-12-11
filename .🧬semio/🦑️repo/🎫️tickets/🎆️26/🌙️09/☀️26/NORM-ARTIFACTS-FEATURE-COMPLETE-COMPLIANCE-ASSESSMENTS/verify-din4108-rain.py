"""🌧️ Compare actual DIN rain decision functions with independent decimal arithmetic."""
from pathlib import Path
from decimal import Decimal
import json, subprocess, sys
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/🌧️rain'
source=(base/'🦀️.rs').read_text();code=source[source.index('fn coating('):source.index('impl CaseCatalogue for RainCases')];rows=json.loads((base/'🧪️tests/cases.json').read_text());q=lambda x:json.dumps(x,ensure_ascii=False)
out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);program=[]
for row in rows:
 if row['entry']=='DINA-21':
  call='coating(%s_f64,%s_f64,%s,%s)'%(row['ww'],row['sd'],q(row['wwReport']),q(row['sdReport']))
 else:
  call='joint(%s,%s,%s_f64,%s)'%(q(row['group']),q(row['shape']),row['height'],q(row['jointReport']))
 program.append('println!("{:?}",%s.map(|(_,pass)|pass));'%call)
source_file=out/'din-rain-witness.rs';source_file.write_text(code+'\nfn main(){'+''.join(program)+'}')
subprocess.run([sys.argv[1],'--edition=2021',str(source_file),'-o',str(out/'din-rain-witness')],check=True)
actual=subprocess.check_output([out/'din-rain-witness'],text=True).splitlines()
for row,result in zip(rows,actual):
 if row['entry']=='DINA-21':
  ww,sd=Decimal(row['ww']),Decimal(row['sd'])
  expected='UnverifiedBasis' if not row['wwReport'].strip() or not row['sdReport'].strip() or min(ww,sd)<0 else ('Pass' if ww<=Decimal('0.5') and sd<=Decimal('2') and ww*sd<=Decimal('0.2') else 'Fail')
 else:
  threshold={'I':Decimal(60),'II':Decimal(80),'III':Decimal(100)}.get(row['group'])
  expected='UnverifiedBasis' if threshold is None or row['shape']!='figure19' or not row['jointReport'].strip() or Decimal(row['height'])<0 else ('Pass' if Decimal(row['height'])>=threshold else 'Fail')
 assert {'Some(true)':'Pass','Some(false)':'Fail','None':'UnverifiedBasis'}[result]==expected==row['expected'],row['id']
assert len(actual)==len(rows)
print(f'{len(rows)} production rain decisions agree with independent Python Decimal boundaries')
host=(Path(__file__).parent/'din4108-witness-host.rs').read_text().replace('pub fn new(_:&str,_:&str)->Self{Self}', 'pub fn new(_:impl Into<String>,_:impl Into<String>)->Self{Self}').replace('  pub const fn scope(mut self,scope:', '  pub const fn example_text(self,_:&str)->Self{self}\n  pub const fn scope(mut self,scope:')
checks=[]
for row in rows:
 values=[]
 for field,key in [('ww','rain_ww'),('sd','rain_sd'),('height','rain_joint_height')]:
  if field in row:values.append('c.values.numbers.insert(%s.into(),%s_f64);'%(q(key),row[field]))
 for field,key in [('wwReport','rain_ww_report'),('sdReport','rain_sd_report'),('group','rain_group'),('shape','rain_joint_shape'),('jointReport','rain_joint_report')]:
  if field in row:values.append('c.values.texts.insert(%s.into(),%s.into());'%(q(key),q(row[field])))
 checks.append('{let e=rain::RainCases::entries().into_iter().find(|e|e.id==%s).unwrap();let mut c=rain::RainCases::new_document_case(&e,"test");%s println!("{:?}",rain::RainCases::evaluate(&e,AnnexChoice::De,&c)[0].status);}'%(q(row['entry']),''.join(values)))
program=host+'\n#[path='+q(str(base/'🦀️.rs'))+'] mod rain;\nuse design_case::CaseCatalogue;fn main(){'+''.join(checks)+'}'
source_file=out/'din-rain-report.rs';source_file.write_text(program)
subprocess.run([sys.argv[1],'-Awarnings','--edition=2021',str(source_file),'-o',str(out/'din-rain-report')],check=True)
actual=subprocess.check_output([out/'din-rain-report'],text=True).splitlines()
assert actual==[row['expected'] for row in rows],actual
print(f'{len(rows)} production rain catalogue reports agree with the neutral cases')
