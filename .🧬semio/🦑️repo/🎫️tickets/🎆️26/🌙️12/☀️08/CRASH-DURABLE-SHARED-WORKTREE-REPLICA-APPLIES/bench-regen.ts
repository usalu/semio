import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {deflateSync} from "node:zlib";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/wt"),tables,"read");
const {queue,book,manifest}=tables;const ids=[...queue.snapshot()].filter(id=>{const p=book.name(id);return p.startsWith(".git/objects/")&&p.length===54&&manifest.operationAt(id)==="put";});
const pick=Array.from({length:300},()=>ids[Math.floor(Math.random()*ids.length)]!);
const oids=pick.map(id=>{const p=book.name(id);return p.slice(13,15)+p.slice(16);});
const r=spawnSync("git",["-C","C:/semio","cat-file","--batch"],{input:oids.join("\n")+"\n",maxBuffer:1<<28});
const buf=r.stdout;let off=0,match=[0,0,0,0],miss=0,n=0;const lv=[1,2,3,0];
for(let i=0;i<oids.length;i++){const nl=buf.indexOf(10,off);const head=buf.subarray(off,nl).toString();off=nl+1;if(head.endsWith("missing")){miss++;continue;}const [,type,size]=head.split(" ");const content=buf.subarray(off,off+Number(size));off+=Number(size)+1;n++;
 const raw=Buffer.concat([Buffer.from(`${type} ${size}\0`),content]);const want=manifest.entryAt(pick[i]!).sha256;
 lv.forEach((l,j)=>{if(createHash("sha256").update(deflateSync(raw,{level:l===0?1:l})).digest("hex")===want&&j===0)match[0]++;});
 if(createHash("sha256").update(deflateSync(raw,{level:1})).digest("hex")===want)match[1]++;
}
console.log(JSON.stringify({n,miss,matchLevel1:match[0],again:match[1]}));
