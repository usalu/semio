import {open} from "node:fs/promises";
import {createHash} from "node:crypto";
import {streamJsonObjectV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🌊️json-stream/🟦️.ts";
const file=await open(process.argv[2]!,"r"),distinct=new Set<string>(),kinds=new Map<string,[number,number]>(),paths=new Set<string>();let total=0,bytes=0,factBytes=0;
for await(const event of streamJsonObjectV1(file,new Set(["owners"]))){
 if("element" in event&&event.key==="owners"){for(const row of (event.element as any).rows){total++;const text=JSON.stringify(row),key=createHash("sha1").update(text).digest("latin1");bytes+=text.length;const seen=distinct.has(key);if(!seen)distinct.add(key);const entry=kinds.get(row.kind)??[0,0];entry[0]++;if(!seen)entry[1]++;kinds.set(row.kind,entry);paths.add(row.path);factBytes+=JSON.stringify(row.fact??null).length;}}
}
await file.close();
console.log(JSON.stringify({total,distinct:distinct.size,distinctPaths:paths.size,rowJsonMB:Math.round(bytes/1048576),factJsonMB:Math.round(factBytes/1048576),kinds:[...kinds].sort((a,b)=>b[1][0]-a[1][0]).slice(0,10)}));
