import {readFileSync} from "node:fs";
const W="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/";
const m:any=await import(W+"🟦️.ts");
const {defaultHostWardenPortsV1}:any=await import(W+"🔁️loop/🟦️.ts");
const {readHostCapacityPolicyV1}:any=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts");
const bp:any=JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8"));
const ports=defaultHostWardenPortsV1({hostPolicy:readHostCapacityPolicyV1(bp.hostCapacity),directory:"/tmp/h424-prof",observe:true});
const rows=await ports.table();
const T=(n:string,f:()=>any)=>{const t=performance.now();const r=f();console.log(n,(performance.now()-t).toFixed(1)+"ms");return r;};
const ws=["/Users/ueli/Documents/semio"];
const w=T("discover",()=>m.discoverWardenWorkspacesV1(rows,ws));
const owned=new Map();
for(let i=0;i<2;i++){
const found=T("classify",()=>m.classifyWardenSubjectsV1(rows,m.HOST_WARDEN_TABLES_V1,{owned,protect:[],workspaces:w,prefixes:[],nowMs:Date.now(),suspendedSince:new Map()}));
T("tree",()=>m.wardenTreeV1(rows,w,12,found.map((s:any)=>s.pid)));
T("others",()=>m.topWardenOthersV1(rows,found,5,[]));
T("foreign",()=>m.foreignWardenHoldersV1(rows,found,1024,new Set([process.pid])));
console.log(found.length);}
