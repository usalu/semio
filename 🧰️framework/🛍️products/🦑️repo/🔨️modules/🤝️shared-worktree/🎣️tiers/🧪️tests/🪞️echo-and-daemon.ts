/** 🪞️ Contract: the echo-revert verdict and the generation of the event daemon follow the vectors of the tiers schema that the Python oracle and the Rust twin play too.
 * @see ../🧬️schema/🔣️.json
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {ECHO_REVERT_POLICY_V1,EVENT_DAEMON_POLICY_V1,echoRevertVerdictV1,eventDaemonGenerationV1,eventDaemonStepV1,type EventDaemonGenerationV1} from "../🟦️.ts";

test("the echo-revert verdict plays every vector and the window is the declared policy",()=>{
 expect(ECHO_REVERT_POLICY_V1).toEqual(schema.definitions.EchoRevertPolicy.const);
 for(const row of fixture.echoReverts)expect(echoRevertVerdictV1(row.record,row.sha256,row.writeMs,row.nowMs,row.windowSeconds,row.held),row.name).toBe((row.verdict) as never);
});

test("the event daemon policy is the declared one and its generation steps play every vector",()=>{
 expect(JSON.parse(JSON.stringify(EVENT_DAEMON_POLICY_V1))).toEqual(schema.definitions.EventDaemonPolicy.const);
 for(const row of fixture.eventDaemons){
  let known:EventDaemonGenerationV1|null=null;
  row.steps.forEach((step,index)=>{
   const moved=eventDaemonStepV1(known,eventDaemonGenerationV1(step.listing,EVENT_DAEMON_POLICY_V1.program));
   known=moved.next;
   expect([known?.pid??null,moved.restarted],`${row.name} step ${index}`).toEqual([step.pid,step.restarted]);
  });
 }
});
