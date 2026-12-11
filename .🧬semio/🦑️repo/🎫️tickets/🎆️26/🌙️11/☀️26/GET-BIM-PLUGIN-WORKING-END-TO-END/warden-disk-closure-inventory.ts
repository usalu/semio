import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {createRequire,isBuiltin} from "node:module";
import {dirname,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),limits={files:400,bytes:16*1024*1024,rss:256*1024*1024,milliseconds:25000},started=Date.now();
const entry="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts";
const parser="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🟦️typescript/🟨️.mjs";
const schema="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json",loop="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop";
const {sourceRuntimeImportsFromBytesV1}=await import(pathToFileURL(resolve(root,parser)).href);
const queue=[resolve(root,entry)],seen=new Set<string>(),files:{path:string;sha256:string;bytes:number}[]=[],unresolved:{path:string;reason:string}[]=[],externals=new Set<string>();let total=0,bound:string|undefined;
while(queue.length){if(seen.size>=limits.files){bound="files";break;}if(total>=limits.bytes){bound="bytes";break;}if(process.memoryUsage().rss>=limits.rss){bound="rss";break;}if(Date.now()-started>=limits.milliseconds){bound="time";break;}
 const file=queue.pop()!;if(seen.has(file))continue;seen.add(file);const path=relative(root,file);if(path.startsWith("..")||path.startsWith("/")){unresolved.push({path,reason:"outside workspace"});continue;}
 let bytes:Buffer;try{bytes=readFileSync(file);}catch(e){unresolved.push({path,reason:String(e)});continue;}total+=bytes.length;files.push({path,sha256:createHash("sha256").update(bytes).digest("hex"),bytes:bytes.length});let imports:string[];try{imports=sourceRuntimeImportsFromBytesV1(file,bytes);}catch(e){unresolved.push({path,reason:String(e)});continue;}
 const req=createRequire(pathToFileURL(file));for(const specifier of imports){if(isBuiltin(specifier))continue;if(!specifier.startsWith(".")){externals.add(specifier);continue;}try{queue.push(req.resolve(specifier));}catch(e){unresolved.push({path,reason:specifier+": "+String(e)});}}
}
files.sort((a,b)=>a.path.localeCompare(b.path));unresolved.sort((a,b)=>a.path.localeCompare(b.path));const roster=JSON.parse(readFileSync(schema,"utf8")).definitions.Sources.const.map((p:string)=>resolve(root,loop,p));const covered=files.filter(f=>roster.includes(resolve(root,f.path))).length;
const result={entry,limits,completed:!bound&&queue.length===0,bound,scanned:files.length,totalBytes:total,peakRssEstimate:process.memoryUsage().rss,elapsedMs:Date.now()-started,unresolved,externals:[...externals].sort(),coveredByWardenRoster:covered,files};const out=resolve(import.meta.dir,"🗑️generated/warden-disk-closure.json");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,JSON.stringify(result,null,2)+"\n");console.log(JSON.stringify({...result,files:undefined,out}));
