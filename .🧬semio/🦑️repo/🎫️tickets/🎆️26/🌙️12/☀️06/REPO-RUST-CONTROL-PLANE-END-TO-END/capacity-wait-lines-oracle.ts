import {writeFileSync} from "node:fs";
import {evaluateHostCapacityV1,hostBlockersV1,readHostCapacityPolicyV1,formatHostCapacityV1,describeHostReasonV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {hostWaitingLineV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import decisionFixture from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
import upgrade from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🧫️fixtures/🔣️.json";
import vectors from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🧫️fixtures/🔣️.json";
const policy=readHostCapacityPolicyV1(decisionFixture.policy);
const worlds=new Map([...(upgrade as any).decisions,...(upgrade as any).agents].map((w:any)=>[w.name,w]));
const rows:any[]=[],seen=new Set<string>();
for(const v of (vectors as any).vectors){
 const world:any=worlds.get(v.world);
 const used=world.policy===undefined?policy:{...policy,memory:{...policy.memory,maximumQuiet:world.policy.maximumQuiet}};
 const evaluation=evaluateHostCapacityV1(used,world.host,world.ledger,world.queue,world.nowMs);
 const mine=evaluation.decisions.find((d:any)=>d.id===v.id);
 if(!mine||mine.verdict!=="wait"||["fits","reduced","override","shrunk","lent"].includes(mine.reason))continue;
 const waiter=world.queue.find((w:any)=>w.request.id===v.id);if(!waiter)continue;
 const key=`${mine.reason}|${v.expect.length}|${evaluation.binding}`;
 if(seen.has(key))continue;seen.add(key);
 const seconds=Math.round((world.nowMs-waiter.arrivedAtMs)/1000);
 const lines:any={};
 for(const language of ["en","de"] as const){
  lines[language]={
   waiting:hostWaitingLineV1(language,waiter.request,world.host,evaluation,world.ledger.length,seconds,used,world.ledger,world.queue,world.nowMs),
   again:formatHostCapacityV1(language,"waitingAgain",{seconds,operation:waiter.request.operation,reason:describeHostReasonV1(language,mine.reason)}),
  };
 }
 rows.push({world:v.world,id:v.id,reason:mine.reason,lines});
}
writeFileSync(process.argv[2]!,JSON.stringify({oracle:"hostWaitingLineV1 of the retired TS client",rows},null,1)+"\n");
console.log(rows.length);
