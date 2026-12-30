import{readFile}from"node:fs/promises";
import{dirname,resolve}from"node:path";
import{pathToFileURL}from"node:url";

const root=process.cwd(),modulePath=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"),{readRustSourceClosureV1}=await import(pathToFileURL(modulePath).href);
const args=process.argv.slice(2),features=args.filter(x=>x.startsWith("--feature=")).map(x=>"feature="+x.slice(10)),manifests=args.filter(x=>!x.startsWith("--feature="));
if(!manifests.length)throw Error("Supply Cargo.toml paths and actual resolved --feature=name flags");
const cfg=["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_pointer_width=32",...features];
for(const name of manifests){
 const manifestPath=resolve(name),manifest=Bun.TOML.parse(await readFile(manifestPath,"utf8")) as any,base=dirname(manifestPath),entry=resolve(base,manifest.lib?.path??"src/lib.rs");
 const deferred:string[]=[]; const rows=await readRustSourceClosureV1([entry],root,cfg,async(path:string)=>readFile(path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT")return null;throw error;}),{manifestDirectory:base,generated:()=>undefined,compilerGenerated:(path:string)=>deferred.push(path)});
 const source=rows.filter((row:{kind:string})=>row.kind==="source");
 console.log(JSON.stringify({package:manifest.package.name,manifest:name,cfg,deferred,declaredFeatures:Object.keys(manifest.features??{}),files:source.length,bytes:source.reduce((n:number,row:{bytes:number})=>n+row.bytes,0),lines:source.reduce((n:number,row:{activeLines:number})=>n+row.activeLines,0),sources:source.map((row:{path:string;bytes:number;activeLines:number})=>({path:row.path,bytes:row.bytes,lines:row.activeLines}))}));
}
