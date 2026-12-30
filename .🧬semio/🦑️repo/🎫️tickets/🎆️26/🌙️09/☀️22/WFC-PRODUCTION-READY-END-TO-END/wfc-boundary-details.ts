/** 📏️ Measures normalized WASI authored source closures without enforcing the ceiling. */
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(),input=process.argv[2]!,output=process.argv[3]!;
const roots=JSON.parse(await readFile(input,"utf8")) as {name:string;directory:string;entry:string;features:string[]}[];
const cfg=["target_arch=wasm32","target_os=wasi","target_env=p2","target_vendor=unknown","target_family=wasm","target_pointer_width=32","target_endian=little"];
const analysis=createRustSourceAnalysisV1(12*1024*1024),rows:unknown[]=[],failures:unknown[]=[];
const read=async(path:string)=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}};
for(const item of roots){
 try{
  const generated=new Set<string>();
  const inputs=await readRustSourceClosureV1([resolve(root,item.entry)],root,[...cfg,...item.features.map(x=>"feature="+x)],read,{manifestDirectory:resolve(root,item.directory),generated(){},compilerGenerated(path,rust){if(rust)generated.add(path);}},analysis);
  const counts=rustSourceCountsV1(inputs);rows.push({...item,counts,generated:generated.size,inputs:inputs.map(x=>({path:x.path,bytes:x.bytes,lines:x.activeLines,kind:x.kind}))});
 }catch(error){const e=error as Error & {key?:string;values?:unknown};failures.push({name:item.name,entry:item.entry,error:e.key??e.message,values:e.values});}
}
const candidates=rows.filter((row:any)=>row.counts.files+row.generated>32||row.counts.bytes>262144||row.counts.lines>4000);
await writeFile(output,JSON.stringify({scope:roots.length,rows,failures,candidates},null,2));
console.log(JSON.stringify({scope:roots.length,completed:rows.length,candidates,failures},null,2));
