from pathlib import Path
import subprocess
import json
import runpy
p=Path(__file__).parent
lane=p/"🗑️generated/n1"
libs={}
fingerprint,=lane.rglob("lib-semio_os_kernel.json")
wanted={n:m for _,n,_,m in json.loads(fingerprint.read_text())["deps"]}
value=next(x for x in lane.rglob("lib-semio_framework_value") if int.from_bytes(bytes.fromhex(x.read_text().strip()),"little")==wanted["semio_framework_value"])
wanted.update({n:m for _,n,_,m in json.loads(value.with_name(value.name+".json").read_text())["deps"] if n in ("serde_json","semio_framework_value_control_contract")})
for name in ("semio_os_kernel","semio_framework_value","semio_framework_value_control_contract","serde_json"):
 files=list(lane.rglob("lib"+name+"-*.rlib"))
 if len(files)>1:
  files=[f for f in files if int.from_bytes(bytes.fromhex((f.parent.parent/"fingerprint"/("lib-"+name)).read_text().strip()),"little")==wanted[name]]
 assert len(files)==1,(name,files);libs[name]=files[0]
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/native-folder-plan-test";args=[rustc,"--edition=2021","--test","-","-o",str(out)]
for name,lib in libs.items():args.extend(["--extern",f"{name}={lib.with_suffix('.rmeta')}","--extern",f"{name}={lib}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
stage=runpy.run_path(str(p/"stage-native-folder-plan.py"))
plan=stage["plan_source"]().replace("//!", "//", 1)
test=(p/"native-folder-plan-test.rs").read_text();test="mod plan {\n"+plan+"\n}\n"+test.split("\n",1)[1]
code=subprocess.run(args,input=test,text=True).returncode
if code:raise SystemExit(code)
for test in ("native_folder_plan_uses_lossless_decimal_string","folder_packet_obeys_original_grants"):subprocess.run([str(out.resolve()),test],check=True)
