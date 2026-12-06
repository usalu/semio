/** ⏳️ Contract: a Cargo run whose only failures are units the broker refused for lack of memory ends as NOT RUN (exit 3, retry later) in English and German, never as the compile error cargo prints; any real error keeps the exit status of Cargo.
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {CARGO_CAPACITY_REFUSAL_POLICY_V1,createCargoCapacityObserverV1,settleCargoCapacityV1} from "../🟦️.ts";
import {PARENT_MEMORY_EXIT_V1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

for(const item of fixture.cases)test(`verdict: ${item.name}`,()=>{
 const observer=createCargoCapacityObserverV1();for(const line of item.lines)observer.line(line);
 expect(observer.refused()).toBe(item.units);
 for(const language of ["en","de"] as const){
  const settled=settleCargoCapacityV1(observer,item.status,"check",language);
  expect(settled.status).toBe(item.status_after);
  if(item.status_after===CARGO_CAPACITY_REFUSAL_POLICY_V1.notRunExit){expect(settled.notice).toContain(language==="en"?"NOT RUN":"NICHT AUSGEFÜHRT");expect(settled.notice).toContain(String(item.units));}else expect(settled.notice).toBeUndefined();
 }
});

test("the refusal status of the policy is the exit status of the build scheduler for a refused unit",()=>{expect(CARGO_CAPACITY_REFUSAL_POLICY_V1.refusedExit).toBe(PARENT_MEMORY_EXIT_V1);});
