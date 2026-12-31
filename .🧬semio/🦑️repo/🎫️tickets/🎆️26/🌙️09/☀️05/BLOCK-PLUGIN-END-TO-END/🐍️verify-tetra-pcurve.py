from pathlib import Path
import json, os, subprocess, sys
root=Path.cwd();ticket=Path(__file__).parent;out=ticket/"🗑️generated";out.mkdir(exist_ok=True)
build=Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD","/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
hub=build/"semio-s-plugin-block-hubs/d5c0b2820036dea4/fingerprint/lib-semio_s_plugin_block_hubs.json"
editor=build/"semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
ids={row[1]:row[3] for row in json.loads(hub.read_text())["deps"]};ids["semio_s_plugin_block_hubs"]=next(row[3] for row in json.loads(editor.read_text())["deps"] if row[1]=="semio_s_plugin_block_hubs")
index={}
for stamp in build.glob("*/*/fingerprint/lib-*"):
 if stamp.suffix=="":
  value=stamp.read_text()
  if len(value)==16:index[int.from_bytes(bytes.fromhex(value),"little")]=stamp
flags=[]
for alias in ["semio_s_plugin_block_hubs","semio_s_artifact_stdio_semio_base","semio_s_artifact_stdio_semio_brep_schema","pack"]:
 stamp=index[ids[alias]];base=stamp.parent.parent/"out";prefix=f"lib{stamp.name[4:].replace('-', '_')}-{stamp.parent.parent.name}";artifact=next(path for path in base.glob(prefix+".*") if path.suffix in (".rlib",".dylib",".so",".dll"));flags += ["--extern",f"{alias}={artifact}"]
 if artifact.with_suffix(".rmeta").exists():flags += ["--extern",f"{alias}={artifact.with_suffix('.rmeta')}"]
deps=out/"value-deps";deps.mkdir(exist_ok=True)
for path in build.glob("*/*/out/*"):
 if path.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
  link=deps/path.name
  if not link.exists():link.symlink_to(path)
fixture=json.loads((root/"✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️tetra-pcurve.json").read_text())
program=r"""
use pack::snapshot::ArtifactPack;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCurve2,SemioBrepSnapshot};
use semio_s_plugin_block_hubs::brep::{admit,encode_source_carrier,Unit,Frame};
fn main(){
 let mut source=SemioBrepSnapshot::decode_pack(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
 println!("counts {} {} {} {} {} {}",source.vertices.len(),source.edges.len(),source.faces.len(),source.coedges.len(),source.shells.len(),source.solids.len());
 let trim=source.coedges.iter_mut().find(|row| row.id=="@ID@").expect("fixture coedge");
 trim.pcurve=Some(BrepCurve2::Line{origin:SemioPoint2{x:@OX@,y:@OY@},direction:SemioPoint2{x:@DX@,y:@DY@}});trim.prange=(@LO@,@HI@);
 let accepted=admit("@NAME@","mm","right-handed-z-up",source.clone());assert!(accepted.is_ok(),"valid trim {accepted:?}");
 let mut bad=source.clone();let row=bad.coedges.iter_mut().find(|row|row.id=="@ID@").unwrap();if let Some(BrepCurve2::Line{origin,..})=&mut row.pcurve{origin.x+=1.};assert!(admit("bad","mm","right-handed-z-up",bad).is_err());
 let pack=source.encode_pack();let bytes=encode_source_carrier("@NAME@",Unit::Millimetre,Frame::ZUp,&pack).unwrap();std::fs::write(std::env::args().nth(2).unwrap(),bytes).unwrap();println!("PASS pinned native planar trim admission and off-trim refusal");
}
"""
values={"@ID@":fixture["coedgeId"],"@NAME@":fixture["sourceId"],"@OX@":str(float(fixture["pcurve"]["origin"][0])),"@OY@":str(float(fixture["pcurve"]["origin"][1])),"@DX@":str(float(fixture["pcurve"]["direction"][0])),"@DY@":str(float(fixture["pcurve"]["direction"][1])),"@LO@":str(float(fixture["pcurve"]["range"][0])),"@HI@":str(float(fixture["pcurve"]["range"][1]))}
for key,value in values.items():program=program.replace(key,value)
binary=out/"tetra-pcurve-admit";cmd=["repo","tools","exec","--light","rustc","--","--edition=2021","-L",f"dependency={deps}",*flags,"-o",str(binary),"-"]
r=subprocess.run(cmd,input=program,text=True)
if r.returncode:sys.exit(r.returncode)
subprocess.run([str(binary),str(root/"✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio"),str(out/"tetra-pcurve.sbrep")],check=True)
