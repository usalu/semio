import {readFileSync} from "node:fs";
const W="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/";
const m:any=await import(W+"🟦️.ts");
const {defaultHostWardenPortsV1}:any=await import(W+"🔁️loop/🟦️.ts");
const {readHostCapacityPolicyV1}:any=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts");
const bp:any=JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8"));
const ports=defaultHostWardenPortsV1({hostPolicy:readHostCapacityPolicyV1(bp.hostCapacity),directory:"/tmp/h424-prof",observe:true});
const rows=await ports.table();
const tb=m.HOST_WARDEN_TABLES_V1;
const srcs:[string,string][]=[...tb.roots.map((s:string)=>["root",s]),...(tb.identities??[]).map((s:string)=>["id",s]),...tb.never.map((s:string)=>["never",s]),...tb.kinds.map((k:any)=>["kind:"+k.name,k.pattern])];
const out:any[]=[];
for(const [n,s] of srcs){const e=m.expandWardenPatternV1(s,["/Users/ueli/Documents/semio"]);if(e===null)continue;const re=new RegExp(e,"u");for(const r of rows){const t=performance.now();re.test(r.command);const d=performance.now()-t;if(d>5)out.push([d.toFixed(0),n,r.command.length,s.slice(0,120),r.command.slice(0,80)]);}}
out.sort((a,b)=>b[0]-a[0]);console.log(out.slice(0,12).map(x=>x.join(" | ")).join("\n"),"\ntotal slow",out.length);
