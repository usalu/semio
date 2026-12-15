/** 🔁️ Contract: the rebuild of a resident service (its serving grant quoted as an upgrade to its whole reservation, asked by every plan of the graph service) is admitted ahead of a waiting head of the line whenever it fits, however the head is marked: a build that waits for the graph service holds the memory the head waits for, so a service that queues behind the head is a cycle (2026-12-15: a site build waited two hours in `graph.host.plan`). The Rust decision reads the same vectors.
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🟦️.ts (`hostServiceWaiterV1`) */
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity as never);

test("a service rebuild that fits is admitted ahead of a waiting top head of the line",()=>{
 for(const row of fixture.cases){
  const decisions=evaluateHostCapacityV1(policy,fixture.host as unknown as HostSampleV1,fixture.ledger as unknown as HostGrantV1[],row.waiters as unknown as HostWaiterV1[],fixture.nowMs).decisions;
  expect(Object.fromEntries(decisions.map(each=>[each.id,each.verdict])),row.name).toEqual(row.verdicts);
 }
});
