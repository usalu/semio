# 🧪 Compile the live parser, serializer and identity sync against minimal host types.
import csv, json, sqlite3, subprocess, tempfile
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket=Path(__file__).parent
io=(root/'🚪️io/📝️text/📸️snapshot/🦀️.rs').read_text()
model=(root/'🧬️schema/📸️snapshot/📚️catalog-model/🦀️.rs').read_text()
def extract(text, name):
 start=text.index('pub fn '+name+'('); opening=text.index('{',start); depth=1
 for i in range(opening+1,len(text)):
  depth+=(text[i]=='{')-(text[i]=='}')
  if depth==0:return text[start:i+1]
 raise ValueError(name)
stubs='''#![allow(dead_code)]
#[derive(Debug)] enum NormError{IncompleteInput{field:String},InvalidValue{field:String,reason:String}}
#[derive(Default)] struct SecurityLimits{max_records:usize,max_field_length:usize} impl SecurityLimits{fn validate_text(&self,_:&str)->Result<(),NormError>{Ok(())}}
#[derive(Default)] struct ExtensionBag;
#[derive(Clone,Copy)] struct SheetId(u16);
#[derive(Clone)] struct RecordFamilyId(String);
struct NativeRecord{family:RecordFamilyId,fields:Vec<String>,extensions:ExtensionBag}
struct ProductIdentity{manufacturer_code:String,product_group:String,article_number:String}
#[derive(Default)] struct GenericAttributes;
enum SheetAttributes{Generic(GenericAttributes)}
struct Configuration{id:String,attributes:SheetAttributes,geometry_ref:Option<String>,function_refs:Vec<String>}
struct CatalogueProduct{id:String,identity:ProductIdentity,title:(String,String),sheet:SheetId,records:Vec<NativeRecord>,configuration:Configuration,accessories:Vec<()>,components:Vec<()>,extensions:ExtensionBag}
struct BuildingSystemNumber(String); impl BuildingSystemNumber{fn parse(s:&str)->Result<Self,NormError>{Ok(Self(s.into()))}fn render(&self)->String{self.0.clone()}}
struct ManufacturerFile{header_version:String,manufacturer:String,building_system_number:BuildingSystemNumber,created:String,charset:String,record_count:u32,extensions:ExtensionBag}
struct ManufacturerCatalog{file:ManufacturerFile,products:Vec<CatalogueProduct>,extensions:ExtensionBag}
fn bilingual(a:impl Into<String>,b:impl Into<String>)->(String,String){(a.into(),b.into())}
fn attributes_from_records(_:SheetId,_:&[NativeRecord])->SheetAttributes{SheetAttributes::Generic(GenericAttributes)}
fn attributes_to_native_line(_:&SheetAttributes)->Option<String>{None}
fn text_in(t:&(String,String),lang:&str)->String{if lang=="de"{t.0.clone()}else{t.1.clone()}}
'''
fixture=json.loads((root/'🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/part-02-record-700.json').read_text())
program=stubs+(extract(model,'record_700_projects_title') if 'pub fn record_700_projects_title(' in model else '')+extract(model,'sync_titles_into_records')+extract(io,'parse_native_text')+extract(io,'serialize_native_text')+extract(model,'sync_identity_into_records')+'''
fn main(){let f=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for l in f.lines().skip(1){let r:Vec<_>=l.split('\\t').collect();let body=r[1].replace('|',"\\n");let count=body.lines().count();let input=format!("010;1;vendor;420.10.1;2025-07;UTF-8;{}\\n{}\\n",count,body);let result=parse_native_text(&input,SecurityLimits{max_records:100,max_field_length:100});let outcome=match result{Err(_)=>"rejected",Ok(mut cat)=>{if r[2]=="manufacturer"{cat.products[0].identity.manufacturer_code="MANUFACTURER".into();sync_identity_into_records(&mut cat.products[0]);}let output=serialize_native_text(&cat);let out_body=output.lines().skip(1).collect::<Vec<_>>().join("|");if r[2]=="manufacturer"&&out_body!=r[1]{"rewritten"}else if out_body!=r[1]{"lost"}else{"preserved"}}};println!("{}\\t{}",r[0],outcome)}}
'''
title_fields=','.join(json.dumps(v,ensure_ascii=False) for v in fixture['fields'])
probe='''let expected:Vec<String>=[TITLE_FIELDS].into_iter().map(str::to_string).collect();let mut p=CatalogueProduct{id:"A".into(),identity:ProductIdentity{manufacturer_code:"v".into(),product_group:"g".into(),article_number:"a".into()},title:("new".into(),"new".into()),sheet:SheetId(2),records:vec![NativeRecord{family:RecordFamilyId("700".into()),fields:expected.clone(),extensions:ExtensionBag}],configuration:Configuration{id:"cfg".into(),attributes:SheetAttributes::Generic(GenericAttributes),geometry_ref:None,function_refs:vec![]},accessories:vec![],components:vec![],extensions:ExtensionBag};sync_titles_into_records(&mut p);eprintln!("technical_700_preserved={}",p.records[0].fields==expected);'''.replace('TITLE_FIELDS',title_fields)
program=program.replace('fn main(){','fn main(){'+probe,1)
rows=list(csv.DictReader((ticket/'part27-native-identity.tsv').open(),delimiter='\t'));generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi27-identity-',dir=generated) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'test')],check=True)
 actual=dict(l.split('\t') for l in subprocess.check_output([str(p/'test'),str(ticket/'part27-native-identity.tsv')],text=True).splitlines())
 db=sqlite3.connect(':memory:')
 for row in rows:
  record=row['body'].split('|')[0].split(';'); valid=db.execute('SELECT ? IN (1,2) OR ? BETWEEN 100 AND 999',(int(record[1]),int(record[1]))).fetchone()[0]
  assert valid and actual[row['case']]==row['expected'],(row,actual)
print(f'Actual Rust parser/serializer/identity sync reproduced {len(rows)} expected outcomes; SQLite independently confirmed publisher field-2 codes')
