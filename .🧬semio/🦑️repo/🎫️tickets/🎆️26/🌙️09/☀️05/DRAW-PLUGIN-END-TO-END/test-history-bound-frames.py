from pathlib import Path
import subprocess
import json
p=Path(__file__).parent
lane=p/"🗑️generated/n1"
libs={}
fingerprint,=lane.rglob("lib-semio_os_history.json")
wanted={n:m for _,n,_,m in json.loads(fingerprint.read_text())["deps"]}
value=next(x for x in lane.rglob("lib-semio_framework_value") if int.from_bytes(bytes.fromhex(x.read_text().strip()),"little")==wanted["semio_framework_value"])
wanted.update({n:m for _,n,_,m in json.loads(value.with_name(value.name+".json").read_text())["deps"] if n=="serde_json"})
for name in ("semio_os_history","protocol","semio_framework_value_native_owned","semio_framework_value","semio_framework_async","serde_json"):
 files=list(lane.rglob("lib"+name+"-*.rlib"))
 if len(files)>1:
  files=[f for f in files if int.from_bytes(bytes.fromhex((f.parent.parent/"fingerprint"/("lib-"+name)).read_text().strip()),"little")==wanted[name]]
 assert len(files)==1,(name,files);libs[name]=files[0]
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/history-bound-frames-test";args=[rustc,"--edition=2021","--test",str(p/"history-bound-frames-native.rs"),"-o",str(out)]
for name,lib in libs.items():args.extend(["--extern",f"{name}={lib.with_suffix('.rmeta')}","--extern",f"{name}={lib}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
code=subprocess.run(args).returncode
if code:raise SystemExit(code)
subprocess.run([str(out.resolve())],check=True)

negative=subprocess.run([rustc,"--edition=2021","--crate-type=lib","--emit=metadata",str(p/"history-bound-frames-borrow-fail.rs"),"-o",str(out.parent/"spr-borrow-should-not-build.rmeta"),*args[6:]],capture_output=True,text=True)
assert negative.returncode!=0 and "E0502" in negative.stderr, negative.stderr
print("immutable SPR source borrow compiler refusal passed")
