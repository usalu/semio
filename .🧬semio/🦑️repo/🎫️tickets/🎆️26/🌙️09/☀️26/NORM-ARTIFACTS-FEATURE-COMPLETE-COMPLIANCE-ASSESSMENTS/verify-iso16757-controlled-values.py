"""🎚️ Compare the actual explicit-list review with independent SQLite."""
from pathlib import Path
import json, sqlite3, subprocess, sys
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📚️part4/🎚️controlled-values'
s=(base/'🦀️.rs').read_text();code=s[s.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]'):s.index('pub(super) fn check_controlled_values')];rows=json.loads((base/'cases.json').read_text());q=lambda x:json.dumps(x,ensure_ascii=False)
out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);program=[]
for row in rows:
 lists=','.join('List{id:%s.into(),values:vec![%s],context_subject_ids:vec![%s]}'%(q(item['id']),','.join(q(x)+'.into()' for x in item['values']),','.join(q(x)+'.into()' for x in item['contexts'])) for item in row['lists'])
 program.append('let d=Dictionary{controlled_lists:vec![%s]};let mut n=100;println!("{:?}",membership(&d,%s,%s,&mut n));'%(lists,q(row['list']),q(row['value'])))
program.append('let d=Dictionary{controlled_lists:vec![List{id:"a".into(),values:vec![],context_subject_ids:vec![]}]};assert_eq!(membership(&d,"a","x",&mut 0),Verdict::Unknown);')
src=out/'iso-controlled-witness.rs';src.write_text('struct List{id:String,values:Vec<String>,context_subject_ids:Vec<String>} struct Dictionary{controlled_lists:Vec<List>}\n'+code+'\nfn main(){'+''.join(program)+'}')
subprocess.run([sys.argv[1],'--edition=2021',str(src),'-o',str(out/'iso-controlled-witness')],check=True)
actual=subprocess.check_output([out/'iso-controlled-witness'],text=True).splitlines();db=sqlite3.connect(':memory:');db.executescript('create table lists(id text, seq integer, contextual integer);create table vals(seq integer,value text);')
for row,result in zip(rows,actual):
 db.executescript('delete from lists;delete from vals;')
 for n,item in enumerate(row['lists']):
  db.execute('insert into lists values(?,?,?)',(item['id'],n,bool(item['contexts'])));db.executemany('insert into vals values(?,?)',[(n,v) for v in item['values']])
 reference=db.execute('''with chosen as (select count(*) n,min(seq) seq,max(contextual) contextual from lists where id=?) select case when trim(?)='' or n<>1 then 'Unknown' when not exists(select 1 from vals where vals.seq=chosen.seq and value=?) then 'NotMember' when contextual then 'Context' else 'Member' end from chosen''',(row['list'],row['list'],row['value'])).fetchone()[0]
 assert result==reference==row['expected'],(row['id'],result,reference,row['expected'])
assert len(actual)==len(rows)
print(f'{len(rows)} production explicit-list cases agree with independent SQLite')
checks=[]
for row in rows:
 lists=','.join('List{id:%s.into(),values:vec![%s],context_subject_ids:vec![%s]}'%(q(item['id']),','.join(q(x)+'.into()' for x in item['values']),','.join(q(x)+'.into()' for x in item['contexts'])) for item in row['lists'])
 value='CatalogueValue::Controlled{value:%s.into(),list_id:%s.into()}'%(q(row['value']),q(row['list']))
 checks.append('''{let d=Dictionary{controlled_lists:vec![%s]};let value=%s;let doc=Iso16757Snapshot{dictionary:d,catalogue:Catalogue{product_series:vec![Series{id:"s".into(),shared_property_values:vec![("p".into(),value.clone())]}],products:vec![Product{id:"p".into(),static_properties:vec![Property{value:value.clone()}],variants:vec![Variant{id:"v".into(),property_values:vec![Property{value}]}]}]}};let mut r=CheckReport::default();controlled::check_controlled_values(&doc,&mut r);assert_eq!(r.checks.len(),3);println!("{:?}",r.checks[0].status);assert!(r.checks.iter().all(|c|c.status==r.checks[0].status));}'''%(lists,value))
script='''extern crate self as semio_s_artifact_norm_iso16757_checks_common;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_s_plugin_norm_compliance;
#[derive(Clone)] pub enum CatalogueValue{Controlled{value:String,list_id:String},Other}
pub struct List{pub id:String,pub values:Vec<String>,pub context_subject_ids:Vec<String>} pub mod part_4{pub use crate::Dictionary;}
pub struct Dictionary{pub controlled_lists:Vec<List>} pub struct Property{pub value:CatalogueValue} pub struct Variant{pub id:String,pub property_values:Vec<Property>} pub struct Product{pub id:String,pub static_properties:Vec<Property>,pub variants:Vec<Variant>} pub struct Series{pub id:String,pub shared_property_values:Vec<(String,CatalogueValue)>} pub struct Catalogue{pub products:Vec<Product>,pub product_series:Vec<Series>} pub struct Iso16757Snapshot{pub dictionary:Dictionary,pub catalogue:Catalogue}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CheckStatus{Pass,Fail,UnverifiedBasis} pub struct Check{pub status:CheckStatus} #[derive(Default)] pub struct CheckReport{pub checks:Vec<Check>} impl CheckReport{pub fn push(&mut self,c:Check){self.checks.push(c)}}
pub fn q_dim(_:f64){} pub fn copy<A:Into<String>,B:Into<String>>(_:A,_:B){} pub fn subject<A:Into<String>,B:Into<String>,C:Into<String>,D:Into<String>>(_:A,_:B,_:C,_:D){}
pub fn assess<A:Into<String>>(_:A,_:&str,_:&str,_:(),_:(),_:(),status:CheckStatus,_:(),_:(),_:Vec<()>)->Check{Check{status}}
'''+f'#[path={q(str(base/"🦀️.rs"))}] mod controlled;\nfn main(){{'+''.join(checks)+'}'
src=out/'iso-controlled-report.rs';src.write_text(script)
subprocess.run([sys.argv[1],'-Awarnings','--edition=2021',str(src),'-o',str(out/'iso-controlled-report')],check=True)
actual=subprocess.check_output([out/'iso-controlled-report'],text=True).splitlines();expected=['Pass' if row['expected']=='Member' else 'Fail' if row['expected']=='NotMember' else 'UnverifiedBasis' for row in rows];assert actual==expected,(actual,expected)
print(f'{len(rows)} production reports cover series, product and variant values')
