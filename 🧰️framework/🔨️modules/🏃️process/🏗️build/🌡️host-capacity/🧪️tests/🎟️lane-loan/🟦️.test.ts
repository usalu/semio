/** 🎟️ Contract: an idle light lane never starves a feasible heavy request. With no small request waiting and none running in the lane, the head of the line whose least need fits only with the lane borrows it (reason `lane-loan`) at once when nothing of ours runs, or once it waited `wait.headOfLineMilliseconds`; the pressure charge stays; a small request is admitted against the real spare while the loan is held (see `🪶️small-request`). The real policy on a 16384 MB host with 9639 MB available and the full 1228 MB swap charge leaves 5135 MB with the lane (9639 - 3276 - 1228) against 3087 MB without it.
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🛤️light-lane/🧪️tests/🦀️.rs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import policyFile from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1((policyFile as unknown as {hostCapacity:unknown}).hostCapacity);
const host=fixture.host as unknown as HostSampleV1;
type World={name:string;host?:Record<string,unknown>;ledger:unknown[];waiters:unknown[];expect:Record<string,[string,string]>};

test("the worlds decide as the fixture says",()=>{
 for(const world of fixture.worlds as unknown as World[]){
  const evaluation=evaluateHostCapacityV1(policy,{...host,...world.host} as HostSampleV1,world.ledger as HostGrantV1[],world.waiters as HostWaiterV1[],fixture.now);
  for(const [id,[verdict,reason]] of Object.entries(world.expect)){const row=evaluation.decisions.find(each=>each.id===id);expect([row?.verdict,row?.reason],`${world.name}: ${id}`).toEqual([verdict,reason]);}
 }
});

test("the borrower is traced as a lane loan and its spare is available - floor - charge with the lane given back",()=>{
 const database=new Database(":memory:");
 try{
  const world=(fixture.worlds as unknown as World[])[0]!,evaluation=evaluateHostCapacityV1(policy,host,[],world.waiters as HostWaiterV1[],fixture.now),row=evaluation.decisions[0]!;
  expect(row.trace?.rule).toBe("lane-loan");
  const spare=(database.query("select ?1 - ?2 - ?3 as spare").get(9639,3276,1228) as {spare:number}).spare;
  expect(spare).toBe(5135);
  expect(evaluation.headroomMegabytes).toBe(spare);
 }finally{database.close();}
});
