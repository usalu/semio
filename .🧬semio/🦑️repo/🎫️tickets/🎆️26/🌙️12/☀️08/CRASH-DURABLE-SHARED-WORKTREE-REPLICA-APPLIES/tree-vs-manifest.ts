import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {createHash} from "node:crypto";import {readdirSync,statSync,readFileSync,writeFileSync,mkdirSync,copyFileSync} from "node:fs";import {dirname,join} from "node:path";
const since=Number(process.argv[2]),out=process.argv[3],backup=process.argv[4];
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files,queue}=tables;
const skip=new Set([".git",".cache","node_modules","target","output",".bun","dist","🗑️generated"]);const rows:any[]=[];
const walk=(d:string,rel:string):void=>{let es;try{es=readdirSync(d,{withFileTypes:true})}catch{return}for(const e of es){if(e.isDirectory()){if(skip.has(e.name))continue;walk(join(d,e.name),rel?rel+"/"+e.name:e.name);}else if(e.isFile()){const p=rel?rel+"/"+e.name:e.name;let s;try{s=statSync(join(d,e.name))}catch{continue}if(s.mtimeMs<since)continue;
 let sha="";try{sha=createHash("sha256").update(readFileSync(join(d,e.name))).digest("hex")}catch{continue}
 const id=book.find(p);const live=id!==undefined&&manifest.live(id)&&manifest.operationAt(id)==="put";const m=live?manifest.shaAt(id!):null;const hms=live?Number(manifest.hlcAt(id!).split("-")[0]):0;
 const cls=m===null?(id!==undefined&&manifest.live(id)?"manifest-"+manifest.operationAt(id!):"not-in-store"):m===sha?"same":s.mtimeMs>hms?"local-newer":"store-newer";
 rows.push({p,cls,mtime:new Date(s.mtimeMs).toISOString().slice(5,19),hlc:hms?new Date(hms).toISOString().slice(5,19):"",origin:live?manifest.hlcAt(id!).split("-").pop():"",known:id!==undefined&&files.live(id)?"known":"unknown",queued:id!==undefined&&queue.hasId(id)});}}};
walk("C:/semio","");
const c:Record<string,number>={};for(const r of rows)c[r.cls]=(c[r.cls]??0)+1;
writeFileSync(out,JSON.stringify(rows));console.log(JSON.stringify({total:rows.length,c}));
if(backup){let n=0;for(const r of rows){if(r.cls==="same")continue;const t=join(backup,r.p);mkdirSync(dirname(t),{recursive:true});try{copyFileSync(join("C:/semio",r.p),t);n++}catch{}}console.log("backed up",n);}
