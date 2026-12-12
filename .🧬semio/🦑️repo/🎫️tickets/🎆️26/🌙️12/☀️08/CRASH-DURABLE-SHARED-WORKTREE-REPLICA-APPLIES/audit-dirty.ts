import {loadLocal,localPathsV1,tablesV1,blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {createHash} from "node:crypto";import {appendFileSync,readdirSync,lstatSync,readFileSync,writeFileSync,existsSync} from "node:fs";import {join} from "node:path";
const since=Date.parse(process.argv[3]??"2026-12-11T00:00:00+01:00"),out=process.argv[2],root="C:/semio",store="S:";
const paths=localPathsV1(root),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files,queue}=tables;
const skip=new Set([".git",".cache","node_modules","target","output",".bun","dist","🗑️generated"]);
const seen=new Set<string>(),rows:any[]=[];let walked=0;
const ms=(h:string)=>Number(h.split("-")[0]);
const iso=(n:number)=>new Date(n).toISOString().slice(5,19);
const blob=(sha:string)=>join(store,"v1","blobs",sha.slice(0,2),sha);
const walk=(d:string,rel:string):void=>{let es;try{es=readdirSync(d,{withFileTypes:true})}catch{return}
 for(const e of es){const p=rel?rel+"/"+e.name:e.name;
  if(e.isDirectory()){if(skip.has(e.name))continue;walk(join(d,e.name),p);}
  else if(e.isFile()||e.isSymbolicLink()){walked++;if(walked%20000===0)console.log("walked",walked,"dirty",rows.length,new Date().toTimeString().slice(0,8));seen.add(p);let s;try{s=lstatSync(join(d,e.name))}catch{continue}
   const id=book.find(p),row=id!==undefined&&files.live(id)?files.entryAt(id):undefined;
   if(s.mtimeMs<since)continue;
   if(row&&row.operation==="put"&&s.size===row.bytes&&s.mtimeMs===row.mtimeMs)continue;
   if(!e.isFile())continue;
   let sha="";try{sha=createHash("sha256").update(readFileSync(join(d,e.name))).digest("hex")}catch{continue}
   if(row&&row.operation==="put"&&row.sha256===sha)continue;
   const head=id!==undefined&&manifest.live(id)?manifest.entryAt(id):undefined;
   rows.push({p,sha,mtime:s.mtimeMs,size:s.size,row:row?{op:row.operation,sha:row.sha256,hlc:row.hlc}:null,head:head?{op:head.operation,sha:head.sha256,hlc:head.hlc}:null,queued:id!==undefined&&queue.hasId(id),pubBefore:existsSync(blob(sha))});
  }}};
walk(root,"");
const gone:any[]=[];
for(const id of files.ids()){if(!files.live(id)||files.operationAt(id)==="delete")continue;const p=book.name(id);if(p.startsWith(".git/")||p.startsWith(".cache/")||seen.has(p))continue;
 if([...skip].some(k=>p.split("/").includes(k)))continue;
 try{lstatSync(join(root,p));}catch{const row=files.entryAt(id),head=manifest.live(id)?manifest.entryAt(id):undefined;gone.push({p,row:{op:row.operation,hlc:row.hlc},head:head?{op:head.operation,hlc:head.hlc,sha:head.sha256}:null,queued:queue.hasId(id)});}}
writeFileSync(out,JSON.stringify({walked,rows,gone}));
console.log(JSON.stringify({walked,dirty:rows.length,gone:gone.length}));
