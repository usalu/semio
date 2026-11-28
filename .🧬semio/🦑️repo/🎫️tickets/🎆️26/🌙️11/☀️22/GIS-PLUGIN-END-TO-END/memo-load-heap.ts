import {readAdmissionMemoV1,ownersOfAdmissionMemoV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
import {heapStats} from "bun:jsc";
const top=(o:any)=>Object.entries(o??{}).sort((a:any,b:any)=>b[1]-a[1]).slice(0,12).map(([k,v])=>k+"="+v).join(" ");
const mb=()=>{Bun.gc(true);return Math.round(process.memoryUsage().heapUsed/1048576);};
const census=(label:string)=>{Bun.gc(true);const s=heapStats() as any;console.log("[DEBUG]",label,"objects",s.objectCount,"heapSize",Math.round(s.heapSize/1048576),"MB extra",Math.round(s.extraMemorySize/1048576),"MB |",top(s.objectTypeCounts));};
census("boot");const base=mb(),memo=await readAdmissionMemoV1(process.argv[2]!,process.argv[3]!,()=>true);
if(memo===undefined){console.log("no memo (scope?)");process.exit(1);}
const afterTable=mb();census("after table");const texts=new Set<string>();let bytes=0;
for(const row of memo.observations){const t=JSON.stringify(row);bytes+=t.length;texts.add(t);}
let refs=0,entries=0;const kept:unknown[]=[];
for await(const entry of ownersOfAdmissionMemoV1(memo)){refs+=entry.rows.length;entries++;kept.push(entry);}
const afterOwners=mb();census("after owners");
console.log(JSON.stringify({observations:memo.observations.length,distinctContent:texts.size,observationJsonMB:Math.round(bytes/1048576),entries,refs,heapMB:{base,afterTable,afterOwners},tableMB:afterTable-base,ownersMB:afterOwners-afterTable}));
