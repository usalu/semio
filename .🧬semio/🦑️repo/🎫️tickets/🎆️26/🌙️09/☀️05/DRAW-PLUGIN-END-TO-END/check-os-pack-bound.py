from pathlib import Path
import json,subprocess
p=Path(__file__).parent;gen=p/"🗑️generated";lane=gen/"n1";f,=lane.rglob("lib-semio_os_pack.json");j=json.loads(f.read_text());extern=[]
for _,name,_,mark in j["deps"]:
 if name=="pack":extern.extend(["--extern",f"{name}={gen}/libpack.rmeta"]);continue
 matches=[]
 for x in lane.rglob("lib-"+name):
  try:
   if int.from_bytes(bytes.fromhex(x.read_text().strip()),"little")==mark:matches.append(x)
  except:pass
 assert len(matches)==1,(name,matches)
 artifacts=list((matches[0].parent.parent/"out").glob("lib"+name+"-*.rmeta")) or list((matches[0].parent.parent/"out").glob("lib"+name+"-*.dylib"));assert len(artifacts)==1,(name,artifacts);extern.extend(["--extern",f"{name}={artifacts[0]}"])
import shutil
shutil.copyfile(gen/"pack-bound-facade.rmeta",gen/"libpack.rmeta")
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();args=[rustc,"--edition=2021","--crate-name","semio_os_pack","--crate-type=lib","--emit=metadata","-Awarnings","-o",str(gen/"libsemio_os_pack_bound.rmeta"),"🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/🦀️.rs",*extern]
for feature in json.loads(j["features"]):args.extend(["--cfg",f'feature="{feature}"'])
args.extend(["-L",f"dependency={gen}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
raise SystemExit(subprocess.run(args).returncode)
