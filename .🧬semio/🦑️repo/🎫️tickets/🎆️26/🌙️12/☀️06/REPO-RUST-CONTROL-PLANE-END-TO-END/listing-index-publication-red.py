from pathlib import Path
import json, os, re, subprocess, sys, tempfile
root=next(Path(sys.argv[1] if len(sys.argv)>1 else ".").glob("🧰*/🛍*/🦑*/🔨*/🎫*tickets"))
source=next(root.glob("📇*/🦀*")).read_text()
body=re.search(r"    fn save_index\(.*?\n    }",source,re.S)[0]
fixture=json.loads(next(root.glob("🧪*/🧫*/listing-index-publication.json")).read_text())
cache=fixture["cache"]
def lit(value): return json.dumps(value,ensure_ascii=False)
harness=r'''
use std::cell::RefCell;
use std::collections::BTreeMap;
type Days = BTreeMap<u32,String>;
const VERSION:u64=2;
struct Document { version:u64, days:Vec<String> }
mod serde_json { pub fn to_string(doc:&super::Document)->Result<String,()> { Ok(format!("{}:{}", doc.version, doc.days.join(","))) } }
struct Store { rows:RefCell<BTreeMap<String,String>> }
impl Store {
 fn write(&self,path:&str,value:&str)->Result<(),()> { self.rows.borrow_mut().insert(path.into(),value.into()); Ok(()) }
 fn replace_file(&self,_path:&str,_value:&str)->Result<(),()> { Err(()) }
 fn rename(&self,_from:&str,_to:&str)->Result<(),()> { Err(()) }
 fn remove_file(&self,path:&str)->Result<(),()> { self.rows.borrow_mut().remove(path).map(|_|()).ok_or(()) }
}
struct Owner { store:Store }
impl Owner {
'''+body+r'''
}
fn main() {
 let owner=Owner{store:Store{rows:RefCell::new(BTreeMap::new())}};
 let cache = CACHE;
 owner.store.write(cache, COMMITTED).unwrap();
 owner.save_index(cache, &BTreeMap::from([(1, REPLACEMENT.to_string())]));
 assert_eq!(owner.store.rows.borrow().get(cache).map(String::as_str), Some(COMMITTED));
}
'''
for key,value in (("CACHE",cache),("COMMITTED",fixture["committed"]),("REPLACEMENT",fixture["replacement"])):
 harness=harness.replace(key,lit(value))
with tempfile.TemporaryDirectory(dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated",prefix="ir-") as directory:
 d=Path(directory); output=d/"probe"; toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
 subprocess.run([toolchain/"bin/rustc","--edition=2021","-o",output,"-"],input=harness,text=True,check=True,env={**os.environ,"TMPDIR":directory,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"})
 raise SystemExit(subprocess.run([output.resolve()]).returncode)
