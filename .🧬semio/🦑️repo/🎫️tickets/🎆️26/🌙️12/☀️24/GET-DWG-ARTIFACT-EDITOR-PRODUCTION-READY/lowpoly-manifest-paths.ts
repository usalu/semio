import {dirname,resolve} from "node:path";
const root="✏️s/🔌️plugins/💠️lowpoly/", errors:string[]=[];
let manifests=0, edges=0;
for await(const path of new Bun.Glob("**/Cargo.toml").scan({cwd:root})){
 const file=root+path, manifest=Bun.TOML.parse(await Bun.file(file).text()) as any; manifests++;
 const check=async(path:string,label:string)=>{edges++;if(!await Bun.file(resolve(dirname(file),path)).exists())errors.push(file+" "+label+" "+path);};
 const walk=async(value:any,parts:string[]=[]):Promise<void>=>{if(!value||typeof value!=="object")return;if(typeof value.path==="string"&&parts.some(part=>part.includes("dependencies")))await check(value.path+"/Cargo.toml",parts.join("."));for(const [key,child] of Object.entries(value))await walk(child,[...parts,key]);};
 await walk(manifest);
 for(const member of manifest.workspace?.members??[])if(!member.includes("*"))await check(member+"/Cargo.toml","workspace member");
 if(manifest.lib?.path)await check(manifest.lib.path,"library");
 for(const test of manifest.test??[])if(test.path)await check(test.path,"test");
}
console.log(JSON.stringify({manifests,edges,errors},null,2));if(errors.length)process.exitCode=1;
