import {expect, test} from "bun:test";
import {applyHostMemorySafetyV1, type HostMemorySafetyV1} from "../🟦️.ts";
import {HOST_WARDEN_POLICY_V1, requireHostWardenV1, type HostWardenDecisionV1} from "../../🟦️.ts";
import fixture from "./final-tick.json" with {type:"json"};

test("the existing Warden final decision matches the shared native replay vectors", () => {
 for (const sequence of fixture.sequences) {
  let calmMilliseconds = sequence.priorCalmMilliseconds;
  for (const tick of sequence.ticks) {
   const base = requireHostWardenV1<HostWardenDecisionV1>("Decision",{...fixture.base,...tick.priorDecision});
   const law = {...fixture.law,...tick.safety} as HostMemorySafetyV1;
   const {decision,terminated} = applyHostMemorySafetyV1(base,law,tick.subjects??[]);
   calmMilliseconds = decision.calmTicks === 0 ? 0 : calmMilliseconds+(tick.intervalMilliseconds??HOST_WARDEN_POLICY_V1.tightMilliseconds);
   const {terminated:expectedTerminated,calmMilliseconds:expectedCalm,...expectedDecision} = tick.expected;
   const want = {...base,...expectedDecision};
   const previous = requireHostWardenV1("Previous",{level:decision.level,calmTicks:decision.calmTicks,swapMilliseconds:decision.swapMilliseconds,calmMilliseconds});
   expect({decision,terminated:[...terminated],previous}, sequence.name).toEqual({
    decision:want,terminated:expectedTerminated,previous:{level:want.level,calmTicks:want.calmTicks,swapMilliseconds:want.swapMilliseconds,calmMilliseconds:expectedCalm},
   });
  }
 }
});
