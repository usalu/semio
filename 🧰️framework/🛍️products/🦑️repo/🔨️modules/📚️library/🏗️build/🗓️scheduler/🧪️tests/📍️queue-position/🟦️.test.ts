import {expect,test} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import {SCHEDULER_POLICY_V1,schedulerTicketStateV1,type SchedulerStateV1} from "../../🟦️.ts";

test("every queued ticket of one shared owner has its position in the fair queue (shared with the Rust twin)",()=>{
 for(const[ticket,position]of Object.entries(fixture.positions))
  expect(schedulerTicketStateV1(SCHEDULER_POLICY_V1,fixture.state as unknown as SchedulerStateV1,ticket,fixture.at)).toEqual({status:"queued",position});
});
