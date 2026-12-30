import {readdir,readFile,stat} from "node:fs/promises";
import {resolve,join} from "node:path";
import {createHash} from "node:crypto";
const mod=async(p:string)=>import(resolve(p));
const {repositoryCachePartitionRootDataV1}=await mod("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
const {frameworkOsViteArtifactInputsV1,frameworkOsViteArtifactPathsV1}=await mod("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts");
const root=repositoryCachePartitionRootDataV1(process.cwd(),"products"),intent={version:1,mode:"release",renderer:"react",command:"build",engines:"renderer"};
console.log(JSON.stringify({root,intent,paths:frameworkOsViteArtifactPathsV1(root,"release")}));
for(const request of frameworkOsViteArtifactInputsV1(root,intent)){
 const row:any={request,entries:[]};try{for(const entry of await readdir(request.path,{withFileTypes:true})){const path=join(request.path,entry.name),info=await stat(path);const item:any={name:entry.name,type:entry.isDirectory()?"directory":"file",bytes:info.size};if(entry.isFile()&&entry.name.endsWith(".json")&&info.size<32768){const bytes=await readFile(path);item.sha256=createHash("sha256").update(bytes).digest("hex");try{item.json=JSON.parse(bytes.toString())}catch{}}row.entries.push(item)}}catch(e){row.error=(e as NodeJS.ErrnoException).code??String(e)}console.log(JSON.stringify(row));
}
for(const tree of frameworkOsViteArtifactPathsV1(root,"release").canvas)for(const file of tree.files){const row:any={source:file.source,destination:join(tree.root,file.name)};for(const [key,path] of [["source",resolve(file.source)],["destination",row.destination]] as const){try{const bytes=await readFile(path);row[key+"Sha256"]=createHash("sha256").update(bytes).digest("hex")}catch(e){row[key+"Error"]=(e as NodeJS.ErrnoException).code??String(e)}}row.equal=!!row.sourceSha256&&row.sourceSha256===row.destinationSha256;console.log(JSON.stringify(row));}
