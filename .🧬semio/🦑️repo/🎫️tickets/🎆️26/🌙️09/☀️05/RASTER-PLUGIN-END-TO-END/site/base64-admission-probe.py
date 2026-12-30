#!/usr/bin/env python3
"""🧪️ Compile and exercise the real cursor admission method against bounded toy controls."""
from pathlib import Path
import argparse, base64, json, os, subprocess, tempfile
parser=argparse.ArgumentParser();parser.add_argument("--rustc",type=Path,required=True);parser.add_argument("--red",action="store_true");args=parser.parse_args()
root=next(parent for parent in Path(__file__).resolve().parents if (parent/"🧰️framework").is_dir())
path=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪜️base64-ingress/🦀️.rs"
s=path.read_text();i=s.index("pub fn begin_at(");end=s.index("/// ⚙️ Advances",i);method=s[i:end].strip()
fixture=json.loads((Path(__file__).parent/"base64-admission-fixture.json").read_text());assert list(base64.b64decode(fixture["text"],validate=True))==fixture["decoded"]
code="""use std::mem::size_of;
#[derive(Debug)] struct OriginalTurnFailure; struct StepContext<'a>{funded:bool,marker:std::marker::PhantomData<&'a ()>}
#[derive(Default)] struct Admission;
struct Demand{items:usize,copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
type OriginalConstructionDemand=Demand;
#[derive(Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
struct RetainedWorkOutcome<T>{result:Result<T,OriginalTurnFailure>,work:u64}
enum Base64Input{OwnedText(String)} struct Base64InputRange{start:usize,end:usize}
struct Base64DecodeCursor<'a>{input:Base64Input,range:Base64InputRange,marker:std::marker::PhantomData<&'a ()>}
impl<'a> Base64DecodeCursor<'a>{fn new_range(input:Base64Input,range:Base64InputRange)->Self{Self{input,range,marker:std::marker::PhantomData}}}
fn admit_original_construction_settled<F>(cx:&mut StepContext<'_>,_:&mut Admission,out:&mut Option<Base64DecodeCursor<'static>>,_:Demand,_:u64,f:F)->Result<bool,OriginalTurnFailure> where F:FnOnce(&mut (),&mut ())->RetainedWorkOutcome<(Base64DecodeCursor<'static>,RetainedCloneProgress)>{if !cx.funded{return Ok(false)}if out.is_none(){*out=Some(f(&mut (),&mut ()).result?.0)}Ok(true)}
#[derive(Default)] struct Ingress{cursor_ready:bool,construction:Admission,cursor:Option<Base64DecodeCursor<'static>>}
impl Ingress { METHOD }
fn main(){let mut x=Ingress::default();let mut text=String::from(TEXT);let ptr=text.as_ptr();let mut c=StepContext{funded:false,marker:std::marker::PhantomData};assert!(!x.begin_at(&mut text,START,&mut c).unwrap());assert!(!x.cursor_ready);assert_eq!(text.as_ptr(),ptr);c.funded=true;assert!(x.begin_at(&mut text,START,&mut c).unwrap());assert!(x.cursor_ready&&text.is_empty());let Base64Input::OwnedText(ref kept)=x.cursor.as_ref().unwrap().input;assert_eq!(kept.as_ptr(),ptr);assert!(x.begin_at(&mut text,START,&mut c).unwrap());println!("denied preserved source; admission moved original and published readiness exactly once");}
"""
code=code.replace("METHOD",method).replace("TEXT",json.dumps(fixture["text"])).replace("START",str(fixture["start"]))
out=Path(__file__).resolve().parent.parent/"🗑️generated";out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=out) as d:
 rs=Path(d)/"probe.rs";exe=Path(d)/("probe.exe" if os.name=="nt" else "probe");rs.write_text(code)
 build=subprocess.run([str(args.rustc),"--edition=2021","-A","warnings",str(rs),"-o",str(exe)],capture_output=True,text=True,timeout=30)
 if args.red:
  assert build.returncode and "expected `;`" in build.stderr,build.stderr
  print("RED: actual begin_at fails Rust syntax");raise SystemExit(0)
 if build.returncode:print(build.stderr);raise SystemExit(build.returncode)
 subprocess.run([str(exe)],check=True,timeout=5)
