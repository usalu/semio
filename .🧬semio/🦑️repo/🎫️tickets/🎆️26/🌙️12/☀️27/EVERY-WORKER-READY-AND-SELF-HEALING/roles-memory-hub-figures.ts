/** 📏️ Read only: what the role split of a stage would publish for the processes running here, and what it costs. Usage: bun roles-memory-hub-figures.ts <stage mirror> <live mirror> */
import {readFileSync} from "node:fs";
const [stage,live]=process.argv.slice(2),H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden";
const next=await import(`${stage}/${H}/🟦️.ts`),old=await import(`${live}/${H}/🟦️.ts`),loop=await import(`${live}/${H}/🔁️loop/🟦️.ts`);
const ports=loop.defaultHostWardenPortsV1({hostPolicy:{},observe:true});
const timed=async<T>(work:()=>T|Promise<T>):Promise<[T,number]>=>{const from=performance.now(),value=await work();return[value,performance.now()-from];};
const [,first]=await timed(()=>ports.table()),[rows,table]=await timed(()=>ports.table()) as [any[],number];
const found=next.classifyWardenSubjectsV1(rows,next.HOST_WARDEN_TABLES_V1,{workspaces:next.discoverWardenWorkspacesV1(rows)}),subjects=next.grantedWardenSubjectsV1(rows,found,loop.readHostWardenGrantsV1(ports.directory),Date.now());
const median=(work:()=>unknown):number=>{const spent=Array.from({length:41},()=>{const from=performance.now();work();return performance.now()-from;}).sort((a,b)=>a-b);return spent[20]!;};
const others=next.topWardenOthersV1(rows,subjects,5,[`${process.env.HOME}/`]),state=JSON.parse(readFileSync(`${ports.directory}/${next.HOST_WARDEN_POLICY_V1.stateFile??"state.json"}`,"utf8"));
console.log(JSON.stringify({rows:rows.length,subjects:subjects.length,others,roleRows:others.filter((row:any)=>row.command.startsWith("role ")).map((row:any)=>`${row.command} ${row.megabytes} MB pid ${row.pid} n=${row.processes}`),
 subjectRoles:subjects.filter((s:any)=>next.wardenFleetRoleV1(rows.find(r=>r.pid===s.pid)?.command??"")!==undefined).map((s:any)=>[s.pid,s.kind]),
 bytes:{old:JSON.stringify(old.topWardenOthersV1(rows,subjects,5)).length,new:JSON.stringify(others).length},
 milliseconds:{tableFirst:first,table,oldOthers:median(()=>old.topWardenOthersV1(rows,subjects,5)),newOthers:median(()=>next.topWardenOthersV1(rows,subjects,5))},
 oldReaderAccepts:old.isHostWardenV1("Mirror",{...state,others})},null,1));
