import {makeRows} from "./rows.ts";
const root=process.argv[2]!;
const W=`${root}/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/`;
const m:any=await import(W+"🟦️.ts");
const rows=makeRows(Number(process.argv[3]??600),Number(process.argv[4]??3),Number(process.argv[5]??1100));
const T=(n:string,f:()=>any)=>{const t=performance.now();const r=f();console.log(n,(performance.now()-t).toFixed(1)+"ms");return r;};
const w=T("discover",()=>m.discoverWardenWorkspacesV1(rows,["/work/semio"]));
for(let i=0;i<2;i++){
const found=T("classify",()=>m.classifyWardenSubjectsV1(rows,m.HOST_WARDEN_TABLES_V1,{owned:new Map(),protect:[],workspaces:w,prefixes:[],nowMs:Date.now(),suspendedSince:new Map()}));
T("tree",()=>m.wardenTreeV1(rows,w,12,found.map((s:any)=>s.pid)));
T("others",()=>m.topWardenOthersV1(rows,found,5,[]));
console.log("subjects",found.length);}
