"""♻️ Verify production lease drop records exact bounded handbacks."""
import json, sqlite3, subprocess, sys
from pathlib import Path
ticket=Path(__file__).parent
document=Path(sys.argv[1]).read_text()
retirement=Path(sys.argv[2]).read_text()
def extract(source,start):
 at=source.index(start)
 return source[at:source.index("\n\n",at)]
rust="""
#![allow(dead_code)]
use std::sync::Mutex;
static RECORDS: Mutex<Vec<(usize, &'static str)>> = Mutex::new(Vec::new());
#[derive(Clone,Copy)] struct UiDocumentHandle {slot:usize}
enum UiArenaHandback { ReleaseAlias, ReturnClaim }
struct Handbacks;
impl Handbacks { fn record(&self, slot:usize, item:UiArenaHandback) { RECORDS.lock().unwrap().push((slot,match item {UiArenaHandback::ReleaseAlias=>"alias",UiArenaHandback::ReturnClaim=>"claim"})); } }
static DOCUMENT_HANDBACKS: Handbacks = Handbacks;
struct UiDocumentLease {handle:Option<UiDocumentHandle>,released:bool,claimed:bool}
""" + extract(retirement,"pub(super) fn hand_back_document_owner").replace("pub(super) fn","fn",1) + "\n" + extract(document,"impl Drop for UiDocumentLease") + """
fn check(released:bool,claimed:bool,expected:&[&str]) {
 RECORDS.lock().unwrap().clear();
 { let _lease = UiDocumentLease {handle:Some(UiDocumentHandle {slot:17}),released,claimed}; }
 let records=RECORDS.lock().unwrap();
 assert_eq!(records.iter().map(|(_,kind)|*kind).collect::<Vec<_>>(),expected);
 assert!(records.iter().all(|(slot,_)|*slot==17));
}
fn main() {
"""
cases=json.loads((ticket/"native-lease-handback-cases.json").read_text())
with sqlite3.connect(":memory:") as db:
 for row in cases:
  expected=[x[0] for x in db.execute("select 'alias' where not ? union all select 'claim' where ?",(row["released"],row["claimed"]))]
  assert expected==row["expected"]
  rust+="check("+", ".join([str(row["released"]).lower(),str(row["claimed"]).lower(),"&"+json.dumps(expected)])+");\n"
rust+=f'println!("Rust and SQLite agreed on {len(cases)} exact lease handback cases");\n}}\n'
out=ticket/"🗑️generated"
out.mkdir(exist_ok=True)
src=out/"native-lease-handback.rs"
binary=out/("native-lease-handback.exe" if sys.platform=="win32" else "native-lease-handback")
src.write_text(rust)
subprocess.run(["rustc","--edition=2024","-Adead_code","-o",str(binary),str(src)],check=True)
subprocess.run([str(binary.resolve())],check=True)
