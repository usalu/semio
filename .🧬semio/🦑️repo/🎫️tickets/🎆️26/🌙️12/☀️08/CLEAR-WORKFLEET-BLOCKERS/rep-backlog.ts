import {readFlatHeadsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {estimateEventsBehindV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/🟦️.ts";
import {readdirSync,readFileSync,statSync} from "node:fs";
const S="/Users/Shared/semio-store";
const heads=await readFlatHeadsV1(S);
const now=Date.now();
const rows:any[]=[];
for(const o of readdirSync(S+"/v1/origins")){
 try{const f=S+"/v1/origins/"+o+"/attest.json",a=JSON.parse(readFileSync(f,"utf8"));
  const per=[...heads].map(([h,hd])=>[h,estimateEventsBehindV1(a.cursors,new Map([[h,hd]]),o)] as const).filter(x=>x[1]>0).sort((x,y)=>y[1]-x[1]);
  rows.push({o,ageMin:Math.round((now-statSync(f).mtimeMs)/60000),sync:a.sync,incoming:a.queue?.incoming,est:estimateEventsBehindV1(a.cursors,heads,o),top:per.slice(0,3).map(x=>x.join(":")).join(" ")});}catch{}
}
rows.sort((x,y)=>y.est-x.est);
for(const r of rows)console.log(JSON.stringify(r));
console.log("HEADS",[...heads].map(([o,h])=>`${o}:${h.segment}/${h.events}/${h.bytes}`).join(" "));
