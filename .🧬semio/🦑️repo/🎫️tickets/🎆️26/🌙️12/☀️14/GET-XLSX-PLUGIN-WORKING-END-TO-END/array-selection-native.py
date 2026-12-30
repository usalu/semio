from pathlib import Path
import json
import subprocess
import sys
import tempfile

base = Path(sys.argv[1]).resolve()
ticket = Path(__file__).parent
editor = base/"✏️editor"
fixture_path = editor/"🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/🧮️array-selection"
fixture = json.loads((fixture_path/"🔣️.json").read_text())
subprocess.run([sys.executable, fixture_path/"🐍️.py"], check=True)
clipboard = (editor/"📋️clipboard/🦀️.rs").read_text()

def section(start, end):
    return clipboard[clipboard.index(start):clipboard.index(end,clipboard.index(start))].strip()

code = """
use std::collections::HashSet;
const XLSX_MAX_ROW:u32=1_048_576;
const XLSX_MAX_COLUMN:u32=16_383;
const MAX_CELLS:usize=16_384;
const CLIPBOARD_DISJOINT_SELECTION:&str="noncontiguous";
const CLIPBOARD_DISJOINT_SELECTION_EN:&str="noncontiguous";
#[derive(Debug)] enum ClipboardError { ParseFailed(String), EmptySelection, Refused(Fault) }
#[derive(Debug)] struct Fault;
impl Fault {fn new(_:semio_plugin::FaultOrigin,_:&str,_:&str)->Self{Self}}
mod semio_plugin {
    pub enum FaultOrigin{App}
    pub mod app{
        #[derive(Clone,Copy)]
        pub struct TableCellPick<'a>{pub scope:&'a str,pub row:u32,pub column:u32}
        impl<'a> TableCellPick<'a>{pub fn parse(_:&'a str)->Option<Self>{None}}
    }
}
fn column_index(letters:&str)->Option<u32>{
    if letters.is_empty(){return None;}
    let mut col=0u32;
    for ch in letters.bytes(){
        if !ch.is_ascii_alphabetic(){return None;}
        col=col.checked_mul(26)?.checked_add((ch.to_ascii_uppercase()-b'A'+1).into())?;
    }
    col.checked_sub(1)
}
fn column_letter(mut col:u32)->String{
    col+=1;let mut s=String::new();
    while col!=0{col-=1;s.insert(0,(b'A'+(col%26) as u8) as char);col/=26;}
    s
}
"""
code+="\n"+section("fn invalid(", "#[derive(Clone)]\nstruct ArrayPacket")
code+="\n"+section("struct Range<'a>", "/// 🧭️ The direction")
code+="\n"+section("pub fn selected_range", "fn clipboard_text")
calls=[]
for row in fixture["ranges"]:
    label=json.dumps(row["id"])
    picked="vec!["+ ",".join(json.dumps(cell)+".to_owned()" for cell in row["selected"])+"]"
    expected=f'Some({json.dumps(row["expected"])})' if row["expected"] else "None"
    calls.append(f'assert_eq!(selected_range({json.dumps(fixture["sheetId"])}, &{picked}).as_deref(),{expected},"{{}}",{label});')
code+="\nfn main(){\n"+"\n".join(calls)+"\n}"
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated",prefix="ar-") as work:
    program=Path(work)/"probe"
    subprocess.run([rustc,"--edition=2021","-A","dead_code","-","-o",str(program)],input=code,text=True,check=True)
    subprocess.run([program],check=True)
print(f"Actual XLSX array-range policy matches all {len(calls)} workbook picks")
