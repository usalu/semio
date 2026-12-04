from pathlib import Path
import csv
import hashlib
import json
import re
import subprocess

root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).resolve().parent
generated=next(x for x in ticket.iterdir() if x.name.endswith("generated"))
base=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any'
codec=(base/'🚪️io/📝️text/📸️snapshot/🦀️.rs').read_text(encoding='utf-8')
schema=(base/'🧬️schema/📸️snapshot/🦀️.rs').read_text(encoding='utf-8')
for definition in ['pub struct CsvField','pub value: String','pub quoted: bool','pub struct CsvRecord','pub fields: Vec<CsvField>','pub struct CsvSnapshot','pub schema: String','pub has_header: bool','pub records: Vec<CsvRecord>']:
 assert definition in schema
start=codec.index('pub(crate) fn parse_csv_records(')
end=codec.index('\n}\npub use snapshot_wire_codec::*;',start)
functions=codec[start:end]
incoming=(base/'🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs').read_text(encoding='utf-8')
outgoing=(base/'🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs').read_text(encoding='utf-8')
def function(source,name):
 start=source.index('pub fn '+name+'(')
 return source[start:source.index('\n}',start)+2]
conversions='mod input { use crate::{CsvSnapshot,TxtSnapshot,semio_framework_diagnostic};\n'+function(incoming,'deserialize')+'\n}\nmod output { use crate::{CsvSnapshot,TxtSnapshot,store};\n'+function(outgoing,'serialize')+'\n}\n'
prefix="""use std::path::Path;
struct CsvField { value:String, quoted:bool }
struct CsvRecord { fields:Vec<CsvField> }
struct CsvSnapshot { schema:String, has_header:bool, records:Vec<CsvRecord> }
struct TxtSnapshot { body:String }
impl TxtSnapshot { fn to_body(&self)->String { self.body.clone() } fn from_body(value:&str)->Self { Self { body:value.into() } } }
mod store { #[derive(Debug)] pub struct PackError; }
mod semio_framework_diagnostic { #[derive(Debug)] pub struct TextError; }
mod standards { pub mod v_rfc4180 { pub mod subsets { pub mod any { pub mod io { pub mod text { pub mod snapshot { pub use crate::{decode_csv_with,encode_csv}; } } } } } } }
const STDIO_CSV_DOCUMENT_SCHEMA:&str="stdio.csv";
"""
suffix=r'''
fn main(){
 let args:Vec<_>=std::env::args_os().collect();
 let input=std::fs::read_to_string(Path::new(&args[1])).unwrap();
 let snapshot=input::deserialize(&TxtSnapshot::from_body(&input)).unwrap();
 assert!(snapshot.has_header && snapshot.schema=="stdio.csv");
 let converted=output::serialize(&snapshot).unwrap();
 let decoded=decode_csv_with(&converted.body,true);
 std::fs::write(Path::new(&args[2]),encode_csv_with(&decoded,"\r\n")).unwrap();
 println!("records={}",snapshot.records.len());
}
'''
rs=generated/'stdio-csv-native-witness.rs'
exe=generated/'stdio-csv-native-witness.exe'
source_file=generated/'stdio-csv-native-input.csv'
output=generated/'stdio-csv-native-output.csv'
rows=json.loads((ticket/'stdio-csv-native-roundtrip.json').read_text(encoding='utf-8'))['records']
with source_file.open('w',encoding='utf-8',newline='') as f: csv.writer(f,lineterminator='\r\n').writerows(rows)
rs.write_text(prefix+functions+conversions+suffix,encoding='utf-8')
subprocess.run(['repo','tools','exec','--light','rustup','--','run','nightly-2026-07-20','rustc','--edition=2021',str(rs),'-o',str(exe)],cwd=root,check=True)
run=subprocess.run([str(exe),str(source_file),str(output)],cwd=root,text=True,capture_output=True,check=True)
assert run.stdout.strip()==f'records={len(rows)}'
with output.open('r',encoding='utf-8',newline='') as f: assert list(csv.reader(f,strict=True))==rows
assert source_file.read_bytes()==output.read_bytes()
print(run.stdout.strip(),'sha256='+hashlib.sha256(output.read_bytes()).hexdigest(),'bytes='+str(output.stat().st_size))
