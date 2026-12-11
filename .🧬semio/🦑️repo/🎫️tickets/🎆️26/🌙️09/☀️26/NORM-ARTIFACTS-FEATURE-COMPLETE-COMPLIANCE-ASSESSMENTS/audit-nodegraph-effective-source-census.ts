/** 🧭 Inspect canonical wasm source closures without compiling. */
import {readFile} from "node:fs/promises";
import {join,resolve,dirname} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const {readRustSourceClosureV1}=await import(pathToFileURL(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
const policy=(await Bun.file(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")).json()).storage.sourceBoundary;
const {effectiveCargoSourceBoundaryV1,cargoSourceBoundaryExcessV1}=await import(pathToFileURL(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts")).href);
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph";
const cfg=["target_arch=wasm32","target_os=unknown","target_env=","target_pointer_width=32","target_family=wasm","debug_assertions","panic=abort"];
for(const entry of ["🧩️component/🦀️.rs","🦀️.rs"]){
 try{
  const rows=await readRustSourceClosureV1([resolve(base,entry)],root,cfg,async path=>readFile(path).catch(error=>error.code==="ENOENT"?null:Promise.reject(error)));
  console.log(entry,rows.length,"files",rows.reduce((n,r)=>n+r.bytes,0),"bytes");
 }catch(error){console.error(entry,String(error));process.exitCode=1;}
}
const pending=[resolve(base,"🧩️component/📦️packages/🦀️rust/Cargo.toml")];
const seen=new Set<string>(); let checked=0; const failures:string[]=[];
while(pending.length){
 const path=pending.pop()!;if(seen.has(path))continue;seen.add(path);
 const file=Bun.file(path);if(!await file.exists())continue;
 const doc=Bun.TOML.parse(await file.text()) as any;
 let workspace:string|undefined=doc.workspace?path:doc.package?.workspace?resolve(dirname(path),doc.package.workspace,"Cargo.toml"):undefined;
 if(!workspace){let dir=dirname(path);while(dir!==dirname(dir)){const candidate=join(dir,"Cargo.toml");if(await Bun.file(candidate).exists()&&(Bun.TOML.parse(await Bun.file(candidate).text()) as any).workspace){workspace=candidate;break}dir=dirname(dir)}}
 const wd=workspace&&await Bun.file(workspace).exists()?Bun.TOML.parse(await Bun.file(workspace).text()) as any:undefined;
 for(const group of [doc,...Object.values(doc.target??{})] as any[])for(const [name,value] of Object.entries(group.dependencies??{}) as [string,any][]){
  if(typeof value!=="object")continue;const dep=value.workspace?wd?.workspace?.dependencies?.[name]:value;const origin=value.workspace&&workspace?dirname(workspace):dirname(path);
  if(dep?.path)pending.push(resolve(origin,dep.path,"Cargo.toml"));
 }
 if(doc.lib?.path){try{
  const rows=await readRustSourceClosureV1([resolve(dirname(path),doc.lib.path)],root,cfg,async p=>readFile(p).catch(error=>error.code==="ENOENT"?null:Promise.reject(error)));
  checked++;const manifest=path.slice(root.length+1),packageName=doc.package?.name,target=(doc.lib.name??packageName.replaceAll("-","_")),kind="library";const b=doc.package?.metadata?.semio?.["rust-source-boundary"];const limit=effectiveCargoSourceBoundaryV1(policy,b,{manifest,packageName,target,kind});const observed={files:rows.length,bytes:rows.reduce((n,r)=>n+r.bytes,0),lines:rows.reduce((n,r)=>n+r.activeLines,0)};const excess=cargoSourceBoundaryExcessV1(limit,observed);if(excess.length)failures.push(`${packageName}: ${JSON.stringify(observed)} over ${JSON.stringify(limit)}`);
 }catch(error){failures.push(`${doc.package?.name}: ${String(error)}`)}}
}
console.log("publication reached", [...seen].some(p=>p.includes("one-item/📬️publication/📦️packages/🦀️rust/Cargo.toml")));
console.log("static local dependency scan",seen.size,"manifests",checked,"closures",failures.length,"findings");
for(const failure of failures)console.log(failure);
