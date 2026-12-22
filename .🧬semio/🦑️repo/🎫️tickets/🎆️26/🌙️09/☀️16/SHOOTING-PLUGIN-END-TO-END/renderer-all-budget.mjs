import {join, dirname, resolve, relative} from "node:path";
import {readFile, readdir} from "node:fs/promises";
import {spawnSync} from "node:child_process";
import {readRustSourceClosureV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root=resolve(process.argv[2]??process.cwd());
const engine=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const rustc=process.env.SEMIO_SOURCE_BUDGET_RUSTC;
if(!rustc)throw Error("Pinned Rust compiler required");
const result=spawnSync(rustc,["--print","cfg","--target","wasm32-unknown-unknown"],{timeout:10000});
if(result.status!==0)throw result.error??Error(result.stderr.toString());
const cfg=result.stdout.toString().trim().split("\n").map(row=>row.replace(/=(".*")$/u,(_,value)=>"="+JSON.parse(value)));
async function manifests(dir){const out=[];for(const entry of await readdir(dir,{withFileTypes:true})){const p=join(dir,entry.name);if(entry.isDirectory()&&!['target','node_modules'].includes(entry.name))out.push(...await manifests(p));else if(entry.isFile()&&entry.name==='Cargo.toml')out.push(p);}return out;}
const rows=[];
for(const manifest of await manifests(engine)){
 const data=Bun.TOML.parse(await readFile(manifest,"utf8"));
 if(!data.package?.name?.includes("wgpu")||!data.lib)continue;
 const dir=dirname(manifest),entry=resolve(dir,data.lib.path??"src/lib.rs"),boundary=data.package.metadata?.semio?.["rust-source-boundary"]??{maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000};
 try{
  const source=await readRustSourceClosureV1([entry],root,cfg,async p=>{try{return await readFile(p)}catch(e){if(e.code==="ENOENT")return null;throw e;}},{manifestDirectory:dir,generated:()=>undefined});
  const count=rustSourceCountsV1(source),limits={bytes:boundary.maxSourceBytes,files:boundary.maxSourceFiles,lines:boundary.maxActiveLines};
  const exceeded=Object.keys(limits).filter(k=>count[k]>limits[k]);
  const row={package:data.package.name,manifest:relative(root,manifest),...count,limits,exceeded};rows.push(row);
  if(exceeded.length)console.log(JSON.stringify({kind:"exceeded",...row}));
 }catch(error){rows.push({package:data.package.name,manifest:relative(root,manifest),error:String(error?.message??error)});}
}
console.log(JSON.stringify({kind:"summary",count:rows.length,exceeded:rows.filter(r=>r.exceeded?.length),near:rows.filter(r=>!r.exceeded?.length&&!r.error&&Object.keys(r.limits).some(k=>r[k]>r.limits[k]*0.9)),incomplete:rows.filter(r=>r.error)}));
