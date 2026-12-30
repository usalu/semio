import {readFile,stat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [root,tree,target,treeRoot=root]=process.argv.slice(2);
const owner="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const {readRustSourceClosureV1,createRustSourceAnalysisV1,rustSourceCountsV1}=await import(pathToFileURL(resolve(owner)).href);
const host=["unix","target_arch=aarch64","target_os=macos","target_family=unix","target_env=","target_vendor=apple","target_endian=little","target_pointer_width=64","panic=unwind"];
const wasi=["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_vendor=unknown","target_endian=little","target_pointer_width=32","panic=abort"];
const base=target==="wasi"?wasi:host;
const analysis=createRustSourceAnalysisV1();
const packages=new Map<string,Set<string>>();
for(const line of (await readFile(tree,"utf8")).split("\n")){
 const hit=/^\S+ v\S+ \((.*)\) features=([^ ]*)/u.exec(line);
 if(!hit?.[1]?.startsWith(treeRoot+"/"))continue;
 const directory=root+hit[1].slice(treeRoot.length);
 const features=packages.get(directory)??new Set<string>();
 for(const name of hit[2].split(",").filter(Boolean))features.add(name);
 packages.set(directory,features);
}
const read=async(path:string)=>{
 try{
  if((await stat(path)).size>8388608)throw Error("Probe file exceeds 8 MiB: "+path);
  return await readFile(path);
 }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
};
let inputs=0,errors=0;
for(const [directory,features] of packages){
 const manifest=Bun.TOML.parse(await readFile(join(directory,"Cargo.toml"),"utf8")) as any;
 const entries=[manifest.lib?.path??"src/lib.rs",...(manifest.build===false?[]:[manifest.build??"build.rs"])];
 if(inputs===0)entries.push(...(manifest.bin??[]).map((bin:{path?:string})=>bin.path??"src/main.rs"));
 for(const entry of new Set(entries)){
  const file=resolve(directory,entry);
  if(await stat(file).catch(()=>null)===null)continue;
  inputs++;
  try{
   const sources=await readRustSourceClosureV1([file],root,[...base,...[...features].map(name=>"feature="+name)],read,{manifestDirectory:directory,generated:()=>undefined},analysis);
   const {bytes,files,lines}=rustSourceCountsV1(sources);
   const policy=manifest.package?.metadata?.semio?.["rust-source-boundary"];
   if(bytes>(policy?.maxSourceBytes??262144)||files>(policy?.maxSourceFiles??32)||lines>(policy?.maxActiveLines??4000))console.log(JSON.stringify({package:manifest.package?.name,file,bytes,files,lines}));
  }catch(error){
   errors++;
   console.log(JSON.stringify({package:manifest.package?.name,file,error:(error as Error).message}));
  }
 }
}
console.log(JSON.stringify({packages:packages.size,inputs,errors}));
