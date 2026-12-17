from pathlib import Path
import subprocess
import json
p=Path(__file__).parent
lane=Path(".cache/b/r/m/u/l/pf4b90")
libs={}
fingerprint,=lane.rglob("lib-semio_framework_pack_record_retained.json")
wanted={n:m for _,n,_,m in json.loads(fingerprint.read_text())["deps"]}
for name in ("semio_framework_pack_record_retained","semio_framework_pack_format_retained","semio_framework_replication_codec"):
 files=list(lane.rglob("lib"+name+"-*.rlib"))
 if len(files)>1:
  files=[f for f in files if int.from_bytes(bytes.fromhex((f.parent.parent/"fingerprint"/("lib-"+name)).read_text().strip()),"little")==wanted[name]]
 assert len(files)==1,(name,files);libs[name]=files[0]
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/pack-skip-test";args=[rustc,"--edition=2021","--test",str(p/"pack-skip-native.rs"),"-o",str(out)]
for name,lib in libs.items():args.extend(["--extern",f"{name}={lib.with_suffix('.rmeta')}","--extern",f"{name}={lib}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
code=subprocess.run(args).returncode
if code:raise SystemExit(code)
subprocess.run([str(out.resolve())],check=True)
