from pathlib import Path
import json,subprocess,re,runpy
p=Path(__file__).parent
generated=p/"🗑️generated";overlay=generated/"pack-bound-schema-document.rs";overlay.write_text(Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📦️document/🦀️.rs").read_text()+"\n"+(p/"pack-bound-owner.rs").read_text())
root=Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🦀️.rs").resolve();source=root.read_text().replace("pub use document::{RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};","pub use document::{BoundPackDocument,RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};")
def replace(m):
 path=m.group(1);return "#[path = "+json.dumps(str(overlay.resolve() if path=="📦️document/🦀️.rs" else (root.parent/path).resolve()),ensure_ascii=False)+"]"
source=re.sub(r"#\[path\s*=\s*\"([^\"]+)\"\]",replace,source)
(generated/"bound-owner").mkdir(exist_ok=True)
lane=generated/"n1";fingerprint,=lane.rglob("lib-semio_framework_pack_record_retained.json");j=json.loads(fingerprint.read_text());extern=[]
for _,name,_,mark in j["deps"]:
 matches=[]
 for f in lane.rglob("lib-"+name):
  try:
   if int.from_bytes(bytes.fromhex(f.read_text().strip()),"little")==mark:matches.append(f)
  except:pass
 assert len(matches)==1,(name,matches)
 artifacts=list((matches[0].parent.parent/"out").glob("lib"+name+"-*.rmeta"))
 if not artifacts:artifacts=list((matches[0].parent.parent/"out").glob("lib"+name+"-*.dylib"))
 assert len(artifacts)==1,(name,artifacts)
 extern.extend(["--extern",f"{name}={artifacts[0]}"])
 rlib=artifacts[0].with_suffix(".rlib")
 if rlib.exists():extern.extend(["--extern",f"{name}={rlib}"])
dirs={x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")};rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();args=[rustc,"--edition=2021","--crate-name","semio_framework_pack_record_retained","--crate-type=lib","--emit=metadata","-Awarnings","-o",str(generated/"bound-owner/libsemio_framework_pack_record_retained.rmeta"),"-",*extern]
for d in dirs:args.extend(["-L",f"dependency={d}"])
result=subprocess.run(args,input=source,text=True).returncode
if result:raise SystemExit(result)
args[args.index("--emit=metadata")]="--emit=link"
args[args.index("-o")+1]=str(generated/"bound-owner/libsemio_framework_pack_record_retained.rlib")
raise SystemExit(subprocess.run(args,input=source,text=True).returncode)
