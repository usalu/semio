from pathlib import Path
import subprocess
import json
p=Path(__file__).parent
lane=Path(".cache/b/r/m/u/l/pf4b90")
libs={}
fingerprint,=lane.rglob("lib-semio_framework_pack_record_retained.json")
wanted={n:m for _,n,_,m in json.loads(fingerprint.read_text())["deps"]}
for name in ("semio_framework_pack_record_retained","semio_framework_pack_format_retained","semio_framework_replication_codec","semio_framework_dsl_record","semio_framework_value","semio_framework_pack_record","semio_framework_value_control_contract","serde_json"):
 files=list(lane.rglob("lib"+name+"-*.rlib"))
 if len(files)>1:
  files=[f for f in files if (name=="serde_json" and "f02f1cc8e28e2438" in f.name) or (name=="semio_framework_value_control_contract" and "e11d2030e427916c" in f.name) or (name in wanted and int.from_bytes(bytes.fromhex((f.parent.parent/"fingerprint"/("lib-"+name)).read_text().strip()),"little")==wanted[name])]
 assert len(files)==1,(name,files);libs[name]=files[0]
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/pack-document-skip-test";args=[rustc,"--edition=2021","--test",str(p/"pack-document-skip-native.rs"),"-o",str(out)]
for name,lib in libs.items():args.extend(["--extern",f"{name}={lib.with_suffix('.rmeta')}","--extern",f"{name}={lib}"])
model=p/"🗑️generated/snapshot-model-linked/libsemio_s_artifact_draw_drawing_model.rlib"
args.extend(["-L",f"dependency={model.parent}","--extern",f"semio_s_artifact_draw_drawing_model={model.with_suffix(chr(46)+chr(114)+chr(109)+chr(101)+chr(116)+chr(97))}","--extern",f"semio_s_artifact_draw_drawing_model={model}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
code=subprocess.run(args).returncode
if code:raise SystemExit(code)
for test in ("verified_pack_replays_without_owning_inline_bytes","inspect_draw_root_tokens","projection_refuses_wrong_shape_and_duplicate_fields","cancel_verified_pack_driver_retires_owned_state"):
 subprocess.run([str(out.resolve()),test,"--nocapture"],check=True)
