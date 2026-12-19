/** 🎟️ Contract: the idle light lane lent to the head of the line adds back to its spare: the real policy on a 16384 MB host with 9639 MB available and the full 1228 MB swap charge leaves 5135 MB with the lane (9639 - 3276 - 1228) against 3087 MB without it, and the borrower is traced as a lane loan. The decisions of the worlds with live ledgers are the subject of `🪶️small-request`, those of the cases of `🟦️.ts`.
 * @see ./🧫️fixtures/🔣️.json
 * @see ../🪶️small-request/🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🛤️light-lane/🧪️tests/🦀️.rs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import policyFile from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import small from "../🪶️small-request/🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1((policyFile as unknown as {hostCapacity:unknown}).hostCapacity);
const host={...small.host,availableMegabytes:9639} as unknown as HostSampleV1;
const waiter={request:{id:"cargo081c02000001",operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:5800,perJobMegabytes:0,cpuPerJob:1},pid:2,startMs:1,arrivedAtMs:small.now-5000} as unknown as HostWaiterV1;

test("the borrower is traced as a lane loan and its spare is available - floor - charge with the lane given back",()=>{
 const database=new Database(":memory:");
 try{
  const evaluation=evaluateHostCapacityV1(policy,host,[],[waiter],small.now),row=evaluation.decisions[0]!;
  expect([row.verdict,row.reason]).toEqual(["admit","lane-loan"]);
  expect(row.trace?.rule).toBe("room");
  const spare=(database.query("select ?1 - ?2 - ?3 as spare").get(9639,3276,1228) as {spare:number}).spare;
  expect(spare).toBe(5135);
  expect(evaluation.headroomMegabytes).toBe(spare);
 }finally{database.close();}
});
