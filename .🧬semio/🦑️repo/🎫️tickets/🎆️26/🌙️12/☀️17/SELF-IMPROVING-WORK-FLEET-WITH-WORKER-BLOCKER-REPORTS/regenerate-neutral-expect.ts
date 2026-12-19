import {readFileSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {readHostCapacityPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {sqliteHostOracleV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔮️sqlite/🟦️.ts";

const file=fileURLToPath(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json",import.meta.url));
const fixture=JSON.parse(readFileSync(file,"utf8")),policy=readHostCapacityPolicyV1(fixture.policy);
const pinned=readHostCapacityPolicyV1({...fixture.policy,gates:{...fixture.policy.gates,cargo:{...fixture.policy.gates.cargo,megabytes:32768}}});
const floors=new Set(["foreign-pressure-never-creates-a-barrier","oversized-request-exceeds-the-whole-budget"]);
for(const group of ["cases","corpus","rampCases","rampCorpus"])for(const row of fixture[group]){
 if(floors.has(row.name))for(const decision of row.expect.decisions)if(decision.reason==="never"){const waiter=row.queue.find((each:any)=>each.request.id===decision.id);waiter.request.minimumMegabytes=waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes;}
 const next=JSON.parse(JSON.stringify(sqliteHostOracleV1(group.startsWith("ramp")?pinned:policy,row)));
 if(JSON.stringify(next)!==JSON.stringify(row.expect)){console.log("changed",group,row.name);row.expect=next;}
}
writeFileSync(file,JSON.stringify(fixture,null,2)+"\n");
