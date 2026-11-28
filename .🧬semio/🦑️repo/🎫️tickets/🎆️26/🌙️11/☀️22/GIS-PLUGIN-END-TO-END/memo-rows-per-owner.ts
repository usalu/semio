import {open} from "node:fs/promises";
import {streamJsonObjectV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🌊️json-stream/🟦️.ts";
const file=await open(process.argv[2]!,"r"),rows=new Map<string,number>();let total=0,entries=0;
for await(const event of streamJsonObjectV1(file,new Set(["owners"]))){
 if("element" in event&&event.key==="owners"){const entry=event.element as {suffix:string;rows:unknown[]};const owner=entry.suffix.split("\0")[0]!;rows.set(owner,(rows.get(owner)??0)+entry.rows.length);total+=entry.rows.length;entries++;}
}
await file.close();
const top=[...rows].sort((a,b)=>b[1]-a[1]).slice(0,12);
console.log(JSON.stringify({entries,owners:rows.size,total,top},null,1));
