import {writeFileSync} from "node:fs";
import {evaluateHostCapacityV1,evaluatePaidGraphHostCapacityV1,readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
const path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
const fixture=JSON.parse(await Bun.file(path).text()),policy=readHostCapacityPolicyV1(fixture.policy);
for(const item of fixture.paidGraphCases){
 for(const [key,evaluate] of [["expect",evaluatePaidGraphHostCapacityV1],["expectLoaned",evaluateHostCapacityV1]] as const){
  const fresh=JSON.parse(JSON.stringify(evaluate(policy,item.host,item.ledger,item.queue,item.nowMs)));
  console.log(item.name.slice(0,50),key,JSON.stringify(fresh.decisions.map((row:any)=>[row.verdict,row.reason,row.trace])));
  item[key]=fresh;
 }
}
writeFileSync(path,JSON.stringify(fixture,null,2)+"\n");
