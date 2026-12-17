import {dirname,join,resolve} from "node:path";
import {mkdir} from "node:fs/promises";
const selectedRun = process.argv[2] ?? "wfywFZi";
if (!/^w[A-Za-z0-9]+$/u.test(selectedRun)) throw new Error("An exact component build run is required");
const d=import.meta.dir,run=resolve(".cache/b/r/m/components/runs",selectedRun,"l"),out=join(d,"🗑️generated","viewer-real-typecheck");
await mkdir(out,{recursive:true});
for (const name of ["cargo-prototype-00-lean.jsonl","unit-graph-prototype-00-lean.json"]) {
 if (!await Bun.file(join(run,name)).exists()) { console.log("PENDING "+selectedRun+" "+name); process.exit(2); }
}
const rows=(await Bun.file(join(run,"cargo-prototype-00-lean.jsonl")).text()).split("\n").flatMap(x=>{try{return[JSON.parse(x)]}catch{return[]}}).filter(x=>x.reason==="compiler-artifact");const graph=await Bun.file(join(run,"unit-graph-prototype-00-lean.json")).json();const units=graph.units;
const names=["semio_framework_job","semio_framework_value","semio_framework_pack_json","semio_framework_2d","semio_plugin","semio_s_artifact_draw_drawing_geometry","semio_s_artifact_draw_drawing_model","semio_s_artifact_draw_drawing_scene","semio_s_artifact_draw_drawing_scene_paint"];
const unit=(name:string)=>units.find((u:any)=>u.target.name===name&&u.platform==="wasm32-wasip2");const paths=new Set<string>();for(const row of rows)for(const p of row.filenames)if((p.endsWith(".rmeta")||p.endsWith(".dylib"))&&await Bun.file(p).exists())paths.add(dirname(p));
const deps=[];for(const name of names){const u=unit(name);const files=u&&rows.filter((x:any)=>x.package_id===u.pkg_id&&x.target.name===name&&JSON.stringify(x.features)===JSON.stringify(u.features)).flatMap((x:any)=>x.filenames).filter((p:string)=>p.includes("/wasm32-wasip2/prototype/build/")&&p.endsWith(".rmeta"));const file=files?.at(-1);if(!file||!await Bun.file(file).exists()){console.log("PENDING "+name);process.exit(2)}deps.push(name+"="+file)}
const source=[['candidate_raster','viewer-candidate-raster.rs'],['candidate_assets','viewer-candidate-assets-json.rs'],['scene_bindings','viewer-scene-bindings-json.rs'],['scene_json_source','viewer-scene-json-source-owned.rs'],['scene_json_turn','viewer-scene-json-turn.rs'],['candidate_json','viewer-candidate-json.rs'],['artboard_work','viewer-artboard-work.rs'],['framing_work','viewer-framing-work.rs']].map(([m,p])=>`#[path=${JSON.stringify(join(d,p))}] mod ${m};`).join('\n');await Bun.write(join(out,"root.rs"),source);const args=["--edition=2021","--target=wasm32-wasip2","-Awarnings","--crate-type=lib","--crate-name","viewer_candidate","--emit=metadata",join(out,"root.rs"),"-o",join(out,"libviewer_candidate.rmeta"),...[...paths].map(p=>"-Ldependency="+p),...deps.flatMap(x=>["--extern",x])];const compiler = process.env.DRAW_VIEWER_RUSTC;
if (!compiler) throw new Error("DRAW_VIEWER_RUSTC must name the exact component compiler");
const result = Bun.spawnSync([compiler,...args],{stdout:"inherit",stderr:"inherit"});if(result.exitCode!==0)process.exit(result.exitCode??1);console.log("Actual Wasm metadata typecheck passed");
