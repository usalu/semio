import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const repo=process.cwd();
const load=async path=>import(pathToFileURL(resolve(repo,path)).href);
const {BUILD_HOST_CAPACITY_POLICY_V1:policy}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts");
const {evaluateHostCapacityV1}=await load("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts");
const {decideLaneAdmissionV1,hostLaneRowV1}=await load("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛤️lanes/🚪️admission/🟦️.ts");
const d=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/🗑️generated/capacity-queue-snapshot.json")),id="f7c1a49a253d8fc7ecbc27b8b7064b6c",w=d.waiters.find(w=>w.request.id===id),now=d.host.atMs,req=w.request;
for(const available of [d.host.availableMegabytes,d.host.availableMegabytes+1000,d.host.availableMegabytes+3000]){
 const host={...d.host,availableMegabytes:available};
 const all=evaluateHostCapacityV1(policy,host,d.grants,d.waiters,now);
 const noGrowth=evaluateHostCapacityV1(policy,host,d.grants,d.waiters.filter(w=>!w.request.label?.startsWith("unit-growth:")),now);
 const lane=decideLaneAdmissionV1({operation:req.operation,priority:req.priority,rows:d.grants.map(g=>hostLaneRowV1(g,policy,now)),waiters:d.waiters.map(w=>({request:w.request,arrivedAtMs:w.arrivedAtMs})),requestId:id,nowMs:now,needMegabytes:req.fixedMegabytes+req.perJobMegabytes,wantedMegabytes:req.fixedMegabytes+req.perJobMegabytes,budgetMegabytes:Math.floor((host.totalMegabytes-all.floorMegabytes)*policy.memory.budgetBasisPoints/10000),waitedMilliseconds:now-w.arrivedAtMs});
 console.log(JSON.stringify({available,headroom:all.headroomMegabytes,all:all.decisions.find(x=>x.id===id),withoutGrowth:noGrowth.decisions.find(x=>x.id===id),lane}));
}
