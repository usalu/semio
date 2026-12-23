import {readdirSync} from "node:fs";
import {join,relative,resolve,dirname} from "node:path";
const root=process.cwd(),limits="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits",admission="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source";
const {limitsReadCrateV1,limitsCfgSetsV1}=await import(join(root,limits,"🦀️crates/🟦️.ts"));
const {readRustSourceClosureV1,rustSourceCountsV1}=await import(join(root,admission,"🟦️.ts"));
const {effectiveCargoSourceBoundaryV1}=await import(join(root,admission,"🎟️admission/🟦️.ts"));
const policy=(await import(join(root,limits,"../../⚡️caching/🔣️policy.json"),{with:{type:"json"}})).default.storage.sourceBoundary;
const manifests:string[]=[];
const walk=(directory:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true})){if(entry.isDirectory()){if(!["node_modules","target","🗑️generated"].includes(entry.name))walk(join(directory,entry.name));}else if(entry.name==="Cargo.toml")manifests.push(relative(root,join(directory,entry.name)));}};
manifests.push("🧰️framework/🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎲️engine-board/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪞️scene-render/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔗️engine-attach/📦️packages/🦀️rust/Cargo.toml");
const skip=process.env.SKIP_NEW_MODULES==="1";
const read=async(path:string)=>{if(skip&&(path.includes("🔤️content-tool/")||path.includes("🧵️draft/")))return new Uint8Array();const file=Bun.file(path);return await file.exists()?new Uint8Array(await file.arrayBuffer()):null;};
const rows:{name:string;manifest:string;target:string;bytes:number;files:number;lines:number;maxBytes:number;maxFiles:number;maxLines:number;error?:string}[]=[];
for(const manifest of manifests.sort()){
 const crate=limitsReadCrateV1(root,manifest);if(!crate){const text=await Bun.file(join(root,manifest)).text();try{Bun.TOML.parse(text);}catch(error){console.error(`UNPARSABLE ${manifest}: ${error}`);process.exitCode=1;}continue;}
 const sets=limitsCfgSetsV1(crate.features);
 for(const entry of crate.entries){
  if(!["lib","lib-test","test"].includes(entry.kind))continue;
  const boundary=effectiveCargoSourceBoundaryV1(policy,crate.ownBoundary,{manifest,packageName:crate.name,target:entry.target,kind:entry.unitKind});
  const row={name:crate.name,manifest,target:entry.kind==="test"?`test ${entry.target}`:entry.kind,bytes:0,files:0,lines:0,maxBytes:boundary.maxSourceBytes,maxFiles:boundary.maxSourceFiles,maxLines:boundary.maxActiveLines} as (typeof rows)[number];
  for(const set of entry.kind==="lib"?sets:sets.slice(0,1)){
   try{const counts=rustSourceCountsV1(await readRustSourceClosureV1([entry.path],resolve(root),entry.kind==="lib"?set.cfg:[...set.cfg,"test"],read,{manifestDirectory:resolve(root,dirname(manifest)),generated:()=>undefined,compilerGenerated:()=>undefined}));
    row.bytes=Math.max(row.bytes,counts.bytes);row.files=Math.max(row.files,counts.files);row.lines=Math.max(row.lines,counts.lines);}
   catch(error){row.error=String((error as Error).message).slice(0,300);}
  }
  rows.push(row);
 }
}
const over=(r:(typeof rows)[number])=>r.bytes>r.maxBytes||r.files>r.maxFiles||r.lines>r.maxLines;
console.log("| crate | target | bytes | byte headroom | files | file headroom | lines | line headroom | state |\n|---|---|---:|---:|---:|---:|---:|---:|---|");
for(const r of rows.sort((a,b)=>b.bytes-a.bytes))console.log(`| ${r.name} | ${r.target} | ${r.bytes} | ${r.maxBytes-r.bytes} | ${r.files} | ${r.maxFiles-r.files} | ${r.lines} | ${r.maxLines-r.lines} | ${r.error?"ERROR "+r.error.replace(/\|/g,"/"):over(r)?"OVER":""} |`);
