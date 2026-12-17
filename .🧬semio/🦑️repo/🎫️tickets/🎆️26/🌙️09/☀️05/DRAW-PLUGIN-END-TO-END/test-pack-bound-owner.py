from pathlib import Path
import subprocess,json
p=Path(__file__).parent;gen=p/"🗑️generated";lane=gen/"n1";f,=lane.rglob("lib-semio_framework_pack_record_retained.json");wanted={n:m for _,n,_,m in json.loads(f.read_text())["deps"]}
value=next(x for x in lane.rglob("lib-semio_framework_value") if int.from_bytes(bytes.fromhex(x.read_text().strip()),"little")==wanted["semio_framework_value"]);wanted.update({n:m for _,n,_,m in json.loads(value.with_name(value.name+".json").read_text())["deps"] if n in ("serde_json","semio_framework_value_control_contract")})
args=[]
for name in ("semio_framework_dsl_record","semio_framework_replication_codec","semio_framework_value","semio_framework_pack_record_schema","semio_framework_pack_record","semio_framework_value_control_contract","serde_json"):
 files=list(lane.rglob("lib"+name+"-*.rlib"))
 if len(files)>1:files=[x for x in files if int.from_bytes(bytes.fromhex((x.parent.parent/"fingerprint"/("lib-"+name)).read_text().strip()),"little")==wanted[name]]
 assert len(files)==1,(name,files);lib=files[0];args.extend(["--extern",f"{name}={lib.with_suffix('.rmeta')}","--extern",f"{name}={lib}"])
for ext in ("rlib",):args.extend(["--extern",f"semio_framework_pack_record_retained={gen}/libsemio_framework_pack_record_retained.{ext}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=gen/"pack-bound-owner-test";status=subprocess.run([rustc,"--edition=2021","--test","-Awarnings",str(p/"pack-bound-owner-native.rs"),"-o",str(out),*args]).returncode
if status:raise SystemExit(status)
for name in ("exact_source_range_and_schema_are_required","wrong_schema_never_replays","immutable_owner_withholds_complete_until_finish_and_close","ordinary_record_path_remains_unbound"):subprocess.run([str(out.resolve()),name,"--nocapture"],check=True)

negative=subprocess.run([rustc,"--edition=2021","--crate-type=lib","--emit=metadata",str(p/"pack-bound-owner-borrow-fail.rs"),"-o",str(gen/"borrow-should-not-build.rmeta"),*args],capture_output=True,text=True)
assert negative.returncode!=0 and "E0502" in negative.stderr, negative.stderr
print("immutable source borrow compiler refusal passed")
