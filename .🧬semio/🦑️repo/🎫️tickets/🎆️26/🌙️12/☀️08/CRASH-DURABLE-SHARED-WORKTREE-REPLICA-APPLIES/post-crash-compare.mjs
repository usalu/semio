import {readdirSync,readFileSync,statSync,existsSync,openSync,readSync,closeSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const store="S:/v1/origins",root="C:/semio",since=Number(process.argv[2]??Date.parse("2026-12-10T20:00:00Z"));
const latest=new Map();
for(const origin of readdirSync(store)){
 const dir=join(store,origin,"segments");if(!existsSync(dir))continue;
 const files=readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().slice(-4);
 for(const f of files){
  if(statSync(join(dir,f)).mtimeMs<since)continue;
  for(const line of readFileSync(join(dir,f),"utf8").split("\n")){
   if(!line.startsWith("{"))continue;let e;try{e=JSON.parse(line);}catch{continue;}
   const ms=Number(String(e.hlc).split("-")[0]);if(ms<since||typeof e.path!=="string")continue;
   const cur=latest.get(e.path);if(!cur||e.hlc>cur.hlc)latest.set(e.path,{hlc:e.hlc,op:e.operation,sha:e.sha256,origin});
  }
 }
}
const skip=new Set([".git",".cache","node_modules","target","output",".bun","dist"]);
const local=[];
(function walk(dir){let es;try{es=readdirSync(dir,{withFileTypes:true});}catch{return;}
 for(const e of es){if(e.isDirectory()){if(skip.has(e.name)||e.name==="🗑️generated")continue;walk(join(dir,e.name));}
  else if(e.isFile()){const p=join(dir,e.name);let s;try{s=statSync(p);}catch{continue;}if(s.mtimeMs>=since)local.push([p,s.mtimeMs,s.size]);}}})(root);
const rows={same:0,peerNewerOrDifferent:[],notInStore:[],nul:[],deletedInStore:[]};
for(const [p,m,size] of local){
 const rel=p.slice(root.length+1).split("\\").join("/");
 let data;try{data=readFileSync(p);}catch{continue;}
 if(size>0&&data.every(b=>b===0))rows.nul.push(rel);
 const sha=createHash("sha256").update(data).digest("hex"),l=latest.get(rel);
 if(!l)rows.notInStore.push([rel,new Date(m).toISOString()]);
 else if(l.op==="delete")rows.deletedInStore.push([rel,l.origin,l.hlc]);
 else if(l.sha===sha)rows.same++;
 else rows.peerNewerOrDifferent.push([rel,new Date(m).toISOString(),l.origin,new Date(Number(l.hlc.split("-")[0])).toISOString()]);
}
console.log(JSON.stringify({localChanged:local.length,storeEvents:latest.size,same:rows.same,nul:rows.nul,peerDiff:rows.peerNewerOrDifferent.length,notInStore:rows.notInStore.length,deletedInStore:rows.deletedInStore.length},null,1));
import {writeFileSync} from "node:fs";writeFileSync(process.argv[3]??"compare.json",JSON.stringify({...rows,notInStore:rows.notInStore.filter(r=>!String(r[0]).includes("⚡️cache"))},null,1));
