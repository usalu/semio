/** 🕰️ One reachable sample does not restart the unreachable time of a waiting request; the samples are `[nowMs, reachable, expected sinceMs]`.
 * @see ../../⛓️hold-and-wait/🟦️.ts */
import {expect,test} from "bun:test";
import type {HostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import {hostUnreachableClockV1,type HostUnreachableClockV1} from "../../⛓️hold-and-wait/🟦️.ts";
import cases from "./🔣️.json";

test("the clock of an unreachable request follows the shared scenarios",()=>{
 for(const scenario of cases.scenarios){
  let clock:HostUnreachableClockV1={};
  for(const [nowMs,reachable,since] of scenario.samples as readonly [number,boolean,number|null][]){
   clock=hostUnreachableClockV1(cases.policy as unknown as HostCapacityPolicyV1,clock,{leastMegabytes:cases.least,possibleMegabytes:reachable?cases.reachable:cases.unreachable,nowMs});
   expect([scenario.name,nowMs,clock.sinceMs??null]).toEqual([scenario.name,nowMs,since]);
  }
 }
});
