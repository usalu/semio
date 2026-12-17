from pathlib import Path
import subprocess
import json
p=Path(__file__).parent
lane=p/"🗑️generated/n1"
libs={}
fingerprint,=lane.rglob("lib-semio_os_kernel.json")
wanted={n:m for _,n,_,m in json.loads(fingerprint.read_text())["deps"]}
for name in ("semio_os_kernel","semio_framework_value_native_owned"):
 files=list(lane.rglob("lib"+name+"-*.rlib"))
 if len(files)>1:
  files=[f for f in files if int.from_bytes(bytes.fromhex((f.parent.parent/"fingerprint"/("lib-"+name)).read_text().strip()),"little")==wanted[name]]
 assert len(files)==1,(name,files);libs[name]=files[0]
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/draw-borrow-pack-envelope-test";args=[rustc,"--edition=2021","--test",str(p/"draw-borrow-pack-envelope-test.rs"),"-o",str(out)]
for name,lib in libs.items():args.extend(["--extern",f"{name}={lib.with_suffix('.rmeta')}","--extern",f"{name}={lib}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
code=subprocess.run(args).returncode
if code:raise SystemExit(code)
subprocess.run([str(out.resolve())],check=True)
