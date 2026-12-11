from pathlib import Path
import json,sqlite3,subprocess,sys

ticket = Path(__file__).resolve().parent
editor = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any') / '✏️editor'
source = (editor / 'bridge-draft.rs').read_text()
parser = source[source.index('const CATEGORY:'):source.index('pub(crate) fn render')]
output = ticket / '🗑️generated'; output.mkdir(exist_ok=True)
generated = output / 'din18599-bridge-draft.rs'; binary = output / 'din18599-bridge-draft.exe'
shim = r'''
use std::collections::BTreeSet;
#[derive(Clone, Copy, PartialEq, Eq)] enum Locale { En, De }
#[derive(Clone, Copy)] enum ThermalBridgeCategory { A, B }
struct ThermalBridgeEvidence {id:String,source:String,length_m:f64,actual_psi_w_mk:f64,reference_psi_w_mk:Option<f64>}
struct ThermalBridgeCorrectionEvidence {category:ThermalBridgeCategory,coverage_confirmed:bool,bridges:Vec<ThermalBridgeEvidence>}
mod semio_framework_pack_json {
    use super::*;
    pub enum JsonMemberPolicy { Reject }
    pub trait Encode { fn encode(&self)->String; }
    impl Encode for String {
        fn encode(&self)->String {
            let mut s=String::from("\"");
            for c in self.chars() { match c { '"'=>s.push_str("\\\""), '\\'=>s.push_str("\\\\"), '\n'=>s.push_str("\\n"), '\r'=>s.push_str("\\r"), '\t'=>s.push_str("\\t"), c if c.is_control()=>s.push_str(&format!("\\u{:04x}",c as u32)), c=>s.push(c) } }
            s.push('"');s
        }
    }
    impl Encode for ThermalBridgeCorrectionEvidence {
        fn encode(&self)->String {
            for locale in [Locale::En,Locale::De] {println!("draft:{}",draft(Some(self),locale).encode());}
            let category=match self.category {ThermalBridgeCategory::A=>"A",ThermalBridgeCategory::B=>"B"};
            let rows=self.bridges.iter().map(|b|format!(r#"{{"id":{},"source":{},"lengthM":{},"actualPsiWMk":{},"referencePsiWMk":{}}}"#,b.id.encode(),b.source.encode(),b.length_m,b.actual_psi_w_mk,b.reference_psi_w_mk.map(|v|v.to_string()).unwrap_or("null".into()))).collect::<Vec<_>>().join(",");
            format!(r#"{{"category":"{}","coverageConfirmed":{},"bridges":[{}]}}"#,category,self.coverage_confirmed,rows)
        }
    }
    pub fn to_json_string<T:Encode>(value:&T)->String {value.encode()}
    pub fn from_json_str<T:From<String>>(input:&str,_:JsonMemberPolicy)->Result<T,()> {
        let mut chars=input.chars();if chars.next()!=Some('"'){return Err(())};let mut result=String::new();
        loop { match chars.next() { Some('"')=>break, Some('\\')=>match chars.next(){Some('n')=>result.push('\n'),Some('r')=>result.push('\r'),Some('t')=>result.push('\t'),Some('"')=>result.push('"'),Some('\\')=>result.push('\\'),Some('u')=>{let hex:String=chars.by_ref().take(4).collect();result.push(char::from_u32(u32::from_str_radix(&hex,16).map_err(|_|())?).ok_or(())?)},_=>return Err(())},Some(c)=>result.push(c),None=>return Err(())} }
        if chars.next().is_some(){return Err(())} Ok(T::from(result))
    }
}
fn main(){use std::io::Read;let mut text=String::new();std::io::stdin().read_to_string(&mut text).unwrap();println!("{}",parse(&text).as_deref().unwrap_or("invalid"));}
'''
def run(text):
 return subprocess.run([str(binary)],input=text,capture_output=True,check=True,text=True).stdout.splitlines()
db=sqlite3.connect(':memory:');cases=json.loads((editor/'bridge-draft.json').read_text())
try:
 generated.write_text(shim+parser)
 compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--']
 subprocess.run(compiler+['--edition','2021',str(generated),'-o',str(binary)],check=True)
 for case in cases:
  actual=run(case['draft'])
  if 'wire' not in case:
   assert actual==['invalid'],(case,actual);continue
  if case['wire'] is None:
   assert actual==['null'],(case,actual);continue
  assert len(actual)==3 and actual[0].startswith('draft:') and actual[1].startswith('draft:'),(case,actual)
  assert json.loads(actual[2])==case['wire'],(case,actual)
  for rendered in actual[:2]:
   text=json.loads(rendered[6:]); again=run(text)
   assert json.loads(again[2])==case['wire'],(case,text,again)
  wire=json.dumps(case['wire'],ensure_ascii=False)
  ids=db.execute("select json_extract(value,'$.id'),json_extract(value,'$.source') from json_each(?,'$.bridges') order by key",(wire,)).fetchall()
  assert ids==[(r['id'],r['source']) for r in case['wire']['bridges']]
 print(f'Production draft parser and SQLite agree on {len(cases)} bilingual, clear, escaped and invalid cases; valid records render and parse in both languages.')
finally:
 generated.unlink(missing_ok=True);binary.unlink(missing_ok=True)
