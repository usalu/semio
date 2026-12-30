from pathlib import Path
from tempfile import TemporaryDirectory
import json,os,shutil,subprocess
root=Path.cwd()
p=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs"
s=p.read_text();i=s.index("fn read_native_bounded(");j=s.index("\n}",i)+2;method=s[i:j]
f=json.loads((p.parent/"🧪️native-guarded-read.json").read_text())
main=r'''
use std::{cell::Cell,io::Cursor};
METHOD
fn main(){
 let data=vec![37;BYTES];let cap=BYTES as u32;
 assert_eq!(read_native_bounded(Cursor::new(&data),Some(cap),&||false).unwrap(),data);
 assert_eq!(read_native_bounded(Cursor::new(&data),Some(cap-1),&||false).unwrap_err(),"import-size-limit");
 assert!(read_native_bounded(Cursor::new(&[]),Some(0),&||false).unwrap().is_empty());
 assert_eq!(read_native_bounded(Cursor::new(&[1]),Some(0),&||false).unwrap_err(),"import-size-limit");
 let calls=Cell::new(0);let stop=||{calls.set(calls.get()+1);calls.get()>CANCEL};
 assert_eq!(read_native_bounded(Cursor::new(&data),Some(cap),&stop).unwrap_err(),"import-cancelled");
}
'''.replace("METHOD",method).replace("BYTES",str(f["bytes"])).replace("CANCEL",str(f["cancelAfterChecks"]))
g=Path(__file__).parent/"🗑️generated";g.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-guarded-read-",dir=g) as d:
 d=Path(d);src=d/"main.rs";exe=d/("check.exe" if os.name=="nt" else "check");src.write_text(main)
 rustc=shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
 subprocess.run([rustc,"--edition=2024","-A","warnings",src,"-o",exe],check=True)
 subprocess.run([exe],check=True)
