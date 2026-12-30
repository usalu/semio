import {readFile} from "node:fs/promises";
import {resolve,dirname,relative,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {createRustSourceAnalysisV1,readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const [targetRoot = process.cwd(), graphPath = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wB8F2Wq/l/unit-graph-release-00-lean.json", snapshot = "/Users/ueli/.l/1123/c/73884f0ba0a8"] = process.argv.slice(2);
const root=resolve(targetRoot),graph=JSON.parse(await readFile(graphPath,"utf8"));
const map=(value:string)=>{const r=relative(snapshot,resolve(value));return r===".."||r.startsWith(".."+sep)?undefined:resolve(root,r);};
const cache=new Map<string,Uint8Array|null>(),read=async(path:string)=>{if(cache.has(path))return cache.get(path)!;try{const bytes=await readFile(path);cache.set(path,bytes);return bytes;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"){cache.set(path,null);return null;}throw error;}};
const memo=createRustSourceAnalysisV1(),seen=new Set<string>(),errors:unknown[]=[],skipped:unknown[]=[];let completed=0,generated=0;
for(const unit of graph.units){
 if(!unit.pkg_id.startsWith("path+file:"))continue;
 const entry=map(unit.target.src_path),url=unit.pkg_id.slice(5).split("#")[0],directory=map(fileURLToPath(url));
 if(!entry||!directory){skipped.push({package:unit.pkg_id,reason:"outside the earlier snapshot root"});continue;}
 const target=unit.platform==="wasm32-wasip2"?["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_pointer_width=32","target_endian=little"]:["target_arch=aarch64","target_os=macos","target_vendor=apple","target_family=unix","target_pointer_width=64","target_endian=little","unix"];
 const cfg=[...target,...unit.features.map((feature:string)=>"feature="+feature)],key=JSON.stringify([entry,cfg]);if(seen.has(key))continue;seen.add(key);
 try{await readRustSourceClosureV1([entry],root,cfg,read,{manifestDirectory:directory,generated:()=>undefined,compilerGenerated:()=>{generated++;}},memo,false);completed++;}
 catch(error){const e=error as any;errors.push({package:unit.pkg_id,file:relative(root,entry),platform:unit.platform??"host",key:e?.key,message:String(e?.message??e),values:e?.values??e?.data??undefined});}
}
console.log(JSON.stringify({root,graph:graphPath,earlierSnapshot:snapshot,unitCount:graph.units.length,distinctLocal:seen.size,completed,generatedReferencesSkipped:generated,skipped,errors},null,2));
if(errors.length)process.exitCode=1;
