/** 🧪️ Typechecks the ticket candidate against the current cached Wasm dependency metadata. */
import {dirname,join,resolve} from "node:path";
const run=resolve(".cache/b/r/m/components/runs/whshlxi"),out=join(import.meta.dir,"🗑️generated","performance-dec10");
const rows=(await Bun.file(join(run,"l","cargo-prototype-00-lean.jsonl")).text()).split("\n").flatMap(line=>{try{return[JSON.parse(line)]}catch{return[]}}).filter(row=>row.reason==="compiler-artifact");
const {units}=await Bun.file(join(run,"l","unit-graph-prototype-00-lean.json")).json();
const unit=(name:string)=>units.find((row:any)=>row.target.name===name&&row.platform==="wasm32-wasip2");
const file=(row:any)=>{const mark=row.platform===null?"/prototype/build/":"/"+row.platform+"/prototype/build/";return rows.filter(x=>x.package_id===row.pkg_id&&x.target.name===row.target.name&&JSON.stringify(x.features)===JSON.stringify(row.features)).flatMap(row=>row.filenames).filter(path=>path.includes(mark)&&((path.endsWith(".rmeta")&&!row.target.kind.includes("proc-macro"))||path.endsWith(".dylib"))).at(-1)};
const paths=new Set<string>();for(const row of rows)for(const path of row.filenames)if(path.endsWith(".rmeta")||path.endsWith(".dylib"))paths.add(dirname(path));
const dep=(name:string)=>{const u=unit(name),p=u&&file(u);if(!p)throw Error("Missing exact Wasm dependency "+name);return name+"="+p};
const value="semio_framework_value",scene="semio_s_artifact_draw_drawing_scene",pixels="semio_framework_pixels",json="semio_framework_pack_json";
const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const asset=resolve(base,"🧬️schema/🎬️scene/🖼️asset/🦀️.rs"),candidate=resolve(import.meta.dir,"viewer-canvas-json-candidate.rs");
const compiler=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
function compile(name:string,source:string,externs:string[],output:string){const args=["--edition=2021","--target=wasm32-wasip2","-Awarnings","--crate-type=lib","--crate-name",name,"--emit=metadata",source,"-o",output,...[out,...paths].map(p=>"-Ldependency="+p),...externs.flatMap(e=>["--extern",e])];const result=Bun.spawnSync([compiler,...args],{stdout:"inherit",stderr:"inherit"});if(result.exitCode)process.exit(result.exitCode)}
const sceneShim=join(out,"scene-multi-namespace.rs"),sceneMetadata=join(out,"libscene_multi.rmeta");
await Bun.write(sceneShim,"pub use "+scene+"::{raster,identity,preparation};\n#[path="+JSON.stringify(asset)+"] pub mod asset;\n");
compile("scene_multi",sceneShim,[dep(scene),dep(pixels),dep(value)],sceneMetadata);
const shim=join(out,"viewer-canvas-candidate.rs");
const source=`use semio_framework_value::{ValueError,ValueRefusalKind,paged::Utf8Text};
use semio_s_artifact_draw_drawing_scene::{asset::PreparedRasterUri,identity::SceneIdentity};
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
struct UriText{identity:SceneIdentity,index:usize,uri:PreparedRasterUri}
impl Utf8Text for UriText{
 fn text_bytes(&self)->usize{self.uri.bytes(self.identity,self.index).map_or(0,<[u8]>::len)}
 fn text_chunk_count(&self)->usize{self.text_bytes().div_ceil(256)}
 fn text_chunk(&self,index:usize)->Option<&str>{let bytes=self.uri.bytes(self.identity,self.index)?;let start=index.checked_mul(256)?;let end=start.saturating_add(256).min(bytes.len());if start>=end{return None}std::str::from_utf8(&bytes[start..end]).ok()}
}
#[path=${JSON.stringify(candidate)}] pub mod candidate;\n#[path=${JSON.stringify(resolve(import.meta.dir,"viewer-records-candidate.rs"))}] pub mod assembly;
`;
await Bun.write(shim,source);
compile("viewer_records_candidate",shim,[scene+"="+sceneMetadata,dep(value),dep(json)],join(out,"libviewer_records_candidate.rmeta"));
console.log("Multi-image candidate compiled against cached real Wasm dependencies.");
