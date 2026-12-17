import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import { OriginalOperationSource, OriginalStockSuccession, originalSourceJob } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts";

const db = new Database(":memory:");
const oracle = db.query(`WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<4),
cases(name, demand) AS (VALUES (char(98,108,111,99,107,101,100), 101), (char(99,111,110,116,114,111,108), 90))
SELECT name,i,demand,CASE WHEN demand<=100 THEN 1 ELSE 0 END AS accepted,
CASE WHEN demand<=100 THEN 100-demand ELSE 100 END AS remaining,
CASE WHEN demand<=100 THEN 1 ELSE 0 END AS work FROM cases CROSS JOIN n
WHERE name=char(98,108,111,99,107,101,100) OR i=1 ORDER BY name,i`).all() as any[];
const observed: any[] = [];
for (const [name, demand] of [["blocked",101],["control",90]] as const) {
  const grant = {maximumItems:100,maximumCopyBytes:100,maximumCapacityBytes:100,maximumReleaseBytes:100,maximumDepth:10};
  const source = new OriginalOperationSource({operation:1n,generation:1n,grant,fuel:100,maximumElapsedUs:1_000_000n},()=>0n);
  let renewals = 0;
  const succession = new OriginalStockSuccession(source, {} as any, {receipt:()=>{},hold:()=>{},succeed:async()=>{renewals++;throw Error("unexpected renewal")}}, new Map());
  succession.started(1n);
  for(let turn=0;turn<8;turn++) succession.observeTurn(true);
  assert.equal(succession.starved,true);
  for (let i=1;i<=(name==="blocked"?4:1);i++) {
    await succession.advance();
    let accepted = false;
    const base = (budget:any, bytes=0n, work=0n) => ({input:budget.input,spent:{copiedItems:0n,copiedBytes:bytes,retainedCapacityBytes:0n,releasedBytes:0n},workUnitsSpent:work});
    const jobs:any = {
      stepJob:async (_job:any,budget:any)=>{accepted=budget.retainedPolicy.maximumCopyBytes>=BigInt(demand);return {...base(budget,accepted?BigInt(demand):0n,accepted?1n:0n),outcome:accepted?{state:"running",byteLength:0n}:undefined}},
      readJobOutput:async (_job:any,budget:any)=>({...base(budget),chunk:undefined}),
      acknowledgeJobOutput:async (_job:any,budget:any)=>({...base(budget),acknowledged:true})
    };
    const result = await originalSourceJob(source,()=>{},1000n,f=>f.step(jobs,1n));
    assert.equal(result.status,"running");
    observed.push({name,i,demand,accepted:Number(accepted),remaining:source.retainedRemaining.maximumCopyBytes,work:source.physicalSpent.workUnitsSpent});
  }
  assert.equal(renewals,0);
  if(name==="blocked") {
    const jobs:any={cancelJob:async (_:any,budget:any)=>({input:budget.input,spent:{copiedItems:0n,copiedBytes:0n,retainedCapacityBytes:0n,releasedBytes:0n},workUnitsSpent:0n,admitted:true})};
    await originalSourceJob(source,()=>{},1000n,f=>f.cancel(jobs,1n),true);
    succession.settled(1n);
    await succession.advance();
    assert.equal(renewals,1);
  }
}
assert.deepEqual(observed,oracle);
console.log(JSON.stringify({ok:true,observed,oracle:"SQLite recursive query",cancelled:"blocked"}));
