import {readdir,rm,stat} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";

const base=join(import.meta.dirname,"🗑️generated"),apply=Bun.argv[2]==="--apply";
const all=(await readdir(base,{withFileTypes:true})).filter(file=>file.isDirectory()).map(file=>file.name);
const known=new Set(all),cutoff=Date.now()-24*3600000;
const removed=new Map<string,number>(),checks=new Map<string,boolean>();
const digest=async(file:string)=>createHash("sha256").update(new Uint8Array(await Bun.file(file).arrayBuffer())).digest("hex");
async function activePaths(){
 const proc=Bun.spawn(["/bin/ps","-Ao","command"],{stdout:"pipe",stderr:"ignore"});
 const output=await new Response(proc.stdout).text();
 if(await proc.exited)throw Error("generated cleanup: process inventory failed");
 return output.split("\n").filter(line=>line.includes("🗑️generated/")).join("\n");
}
const isActive=(processes:string,name:string)=>processes.includes("🗑️generated/"+name+"/")||
 processes.includes("🗑️generated/"+name+" ")||processes.includes("🗑️generated/"+name+"\n");
let processes=await activePaths();
for(const name of all.sort()){
 const match=/^([A-Za-z0-9._-]+)-(?:a|b|reproduce|shadow)$/u.exec(name);
 if(!match)continue;
 const retained=match[1]+"-auth";
 if(!known.has(retained)||isActive(processes,name))continue;
 const path=join(base,name),anchor=join(base,retained);
 if((await stat(path)).mtimeMs>=cutoff)continue;
 const entries=await readdir(path,{withFileTypes:true});
 if(entries.length<6||entries.length>12||entries.some(entry=>!entry.isFile()))continue;
 const marker=Bun.file(join(anchor,".ifc-poc.json"));
 if(!await marker.exists())continue;
 const manifest=await marker.json() as {files?:{path:string;bytes:number;sha256:string}[]};
 const files=manifest.files;
 if(!Array.isArray(files)||files.length!==entries.length||
  files.some(file=>!/^[A-Za-z0-9._-]+$/u.test(file.path)||file.path==="."||file.path===".."||
   !Number.isSafeInteger(file.bytes)||file.bytes<0||!/^[a-f0-9]{64}$/u.test(file.sha256)))continue;
 if(entries.map(entry=>entry.name).sort().join()!==files.map(file=>file.path).sort().join())continue;
 let matches=true;
 for(const file of files){
  const copy=join(path,file.path),preserved=join(anchor,file.path);
  let exact=checks.get(preserved);
  if(exact===undefined){
   exact=await Bun.file(preserved).exists()&&Bun.file(preserved).size===file.bytes&&await digest(preserved)===file.sha256;
   checks.set(preserved,exact);
  }
  if(!exact||Bun.file(copy).size!==file.bytes||await digest(copy)!==file.sha256){matches=false;break;}
 }
 if(!matches)continue;
 if(apply){
  if(removed.size%25===0)processes=await activePaths();
  if(isActive(processes,name)||(await stat(path)).mtimeMs>=cutoff)continue;
  await rm(path,{recursive:true});
 }
 removed.set(name,files.reduce((sum,file)=>sum+file.bytes,0));
}
console.log(JSON.stringify({applied:apply,bytes:[...removed.values()].reduce((a,b)=>a+b,0),directories:removed.size,
 first:[...removed.keys()].slice(0,8),last:[...removed.keys()].slice(-8)}));
