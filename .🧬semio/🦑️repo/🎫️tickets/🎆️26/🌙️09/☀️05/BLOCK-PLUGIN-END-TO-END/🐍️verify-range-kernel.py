"""🧪️ Compile the current kernel against its pinned direct dependencies."""
import json, os, subprocess, tempfile, sys
from pathlib import Path
root=Path.cwd(); build=Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD","/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build")); mode=sys.argv[1] if len(sys.argv)>1 else "kernel"
fp=build/("semio-framework-kernel/0ef79ff11ecf9e59/fingerprint/lib-semio_framework_kernel.json" if mode=="kernel" else "semio-plugin-result-page/91aab05b98c69a73/fingerprint/lib-semio_plugin_result_page.json")
index={}
for f in build.glob("*/*/fingerprint/lib-*.json"):
 stamp=f.with_suffix("")
 if stamp.is_file():
  try:index[int.from_bytes(bytes.fromhex(stamp.read_text()),"little")]=f
  except ValueError:pass
meta=json.loads(fp.read_text()); generated=Path(__file__).parent/"🗑️generated"; generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="range-kernel-",dir=generated) as t:
 out=Path(t);deps=out/"deps";deps.mkdir()
 for a in build.glob("*/*/out/*"):
  if a.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=deps/a.name
   if not link.exists():link.symlink_to(a)
 alias="semio_framework_kernel" if mode=="kernel" else "semio_plugin_result_page"
 source=root/("🧰️framework/🔨️modules/🎠️kernel/🦀️.rs" if mode=="kernel" else "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️/🦀️.rs")
 args=["rustc","--edition=2021","--crate-name",alias,"--crate-type=rlib",str(source),"-L",f"dependency={deps}"]
 for feature in json.loads(meta["features"]):args += ["--cfg",f'feature="{feature}"']
 dep_artifacts={}
 for _,alias,_,identity in meta["deps"]:
  if alias=="build_script_build":continue
  dep=index[identity]; lane=dep.parent.parent; name=dep.name.removeprefix("lib-").removesuffix(".json")
  artifact=next(x for x in (lane/"out").glob(f"lib{name}-{lane.name}.*") if x.suffix in {".rlib",".dylib",".so",".dll"})
  dep_artifacts[alias]=artifact
  args += ["--extern",f"{alias}={artifact}"]
  if artifact.with_suffix(".rmeta").is_file():args += ["--extern",f"{alias}={artifact.with_suffix('.rmeta')}"]
 subprocess.run([*args,"-o",str(out/"libsemio_plugin_result_page.rlib" if mode=="page" else out/"libsemio_framework_kernel.rlib")],check=True)
 print("Actual current",mode,"compiled with pinned direct dependencies")
 if mode=="page":
  serde=build/"serde_json/762d0aeb02e5f2c1/out/libserde_json-762d0aeb02e5f2c1.rlib"
  fixture=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️retained-byte-range.json").read_text(); plan=json.dumps(json.loads(fixture)["plan"],separators=(",",":"))
  source="""use semio_plugin_result_page::result_page_wire::PublicationWire; use semio_framework_value::NativeEncodeControl;
#[test] fn exact_range_wire(){ let plan=PLAN;let source=PublicationWire::RetainedRange{filename:"ImportedMesh.sbrep",mime:"application/octet-stream",plan};let mut bytes=[0u8;4096];let mut observer=|_|true;let mut control=NativeEncodeControl::new(4096,&mut observer);let result=source.write_into(&mut bytes,8,4096,&mut control);result.result.unwrap();let value:serde_json::Value=serde_json::from_slice(&bytes[..result.written]).unwrap();assert_eq!(value[2],"retained-byte-range-v1");assert_eq!(value[3].as_str().unwrap(),plan);assert!(value[3].is_string());}
""".replace("PLAN",json.dumps(plan))
  value=dep_artifacts["semio_framework_value"]; args=["rustc","--edition=2021","--test","-","-L",f"dependency={deps}","--extern",f"semio_plugin_result_page={out/'libsemio_plugin_result_page.rlib'}","--extern",f"semio_framework_value={value}","--extern",f"semio_framework_value={value.with_suffix('.rmeta')}","--extern",f"serde_json={serde}","--extern",f"serde_json={serde.with_suffix('.rmeta')}","-o",str(out/"page-test")]
  subprocess.run(args,input=source,text=True,check=True);subprocess.run([out/"page-test"],check=True)
