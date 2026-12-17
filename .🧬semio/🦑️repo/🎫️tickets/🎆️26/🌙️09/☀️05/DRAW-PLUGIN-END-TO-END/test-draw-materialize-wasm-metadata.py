from pathlib import Path
import json,subprocess
ticket=Path(__file__).resolve().parent
out=(ticket/"🗑️generated/draw-materialize-graph").resolve()
lane=Path(".cache/b/r/m/u/l/pd81041").resolve()
roots=[lane/"wasm32-wasip2/prototype/build",lane/"prototype/build"]
records={};dirs=set()
for root in roots:
 if not root.exists():continue
 for p in root.glob("*/*/fingerprint/lib-*"):
  if p.suffix==".json":continue
  try:mark=int.from_bytes(bytes.fromhex(p.read_text().strip()),"little")
  except (ValueError,OSError):continue
  outdir=p.parent.parent/"out";name=p.name.removeprefix("lib-");hashname=p.parent.parent.name
  artifacts=[outdir/("lib"+name+"-"+hashname+ext) for ext in (".rmeta",".dylib",".so",".dll")]
  artifacts=[x for x in artifacts if x.exists()]
  if len(artifacts)!=1:continue
  records[mark]=(name,artifacts[0]);dirs.add(outdir)
def unit(package):
 found=list((roots[0]/package).glob("*/fingerprint/lib-*.json"))
 if len(found)!=1:raise RuntimeError(f"{package}: expected one fingerprint, found {len(found)}")
 return json.loads(found[0].read_text())
def dependencies(package):
 return {name:records[mark][1] for _,name,_,mark in unit(package)["deps"]}
base=dependencies("semio-framework-pack-json")
decode=dependencies("semio-draw-member-decode")
rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
def build(name,source,dependencies):
 dest=out/("lib"+name+"-wasm.rmeta")
 args=[rustc,"--target","wasm32-wasip2","--edition=2021","--crate-type=lib","--crate-name",name,"--emit=metadata","-Cmetadata=draw_materialize_probe","-Awarnings",str(out/source),"-o",str(dest)]
 for n,p in dependencies.items():args.extend(["--extern",f"{n}={p}"])
 for d in dirs|{out}:args.extend(["-L",f"dependency={d}"])
 print("Checking",name,flush=True)
 subprocess.run(args,check=True)
 return dest
pack=build("semio_framework_pack_json","pack-json-overlay.rs",base)
deps={k:decode[k] for k in ("semio_framework_value","semio_framework_value_native_owned","semio_s_artifact_draw_drawing_mutations")};deps["semio_framework_pack_json"]=pack
native=build("semio_draw_member_materialize","native.rs",deps)
deps["semio_draw_member_materialize"]=native
build("semio_draw_member_decode","decode.rs",deps)
print("Exact staged framework and both Draw wrappers typecheck against the existing Wasm artifacts.")
