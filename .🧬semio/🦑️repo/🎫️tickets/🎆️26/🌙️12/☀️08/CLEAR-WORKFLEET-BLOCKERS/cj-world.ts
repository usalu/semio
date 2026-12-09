import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import neutral from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
import stored from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🧫️fixtures/🔣️.json";
const worlds=[...(stored as any).decisions,...(stored as any).agents],w=worlds.find((x:any)=>x.name==="upgrade-7");
const p=readHostCapacityPolicyV1(neutral.policy);
const e=evaluateHostCapacityV1(p,w.host,w.ledger,w.queue,w.nowMs);
console.log(JSON.stringify({policyLane:(neutral.policy as any).lightLane,decisions:e.decisions.map((d:any)=>[d.id,d.verdict,d.reason]),q:w.queue.map((q:any)=>[q.request.id,q.request.fixedMegabytes,q.request.minimumJobs,q.request.perJobMegabytes])}));
