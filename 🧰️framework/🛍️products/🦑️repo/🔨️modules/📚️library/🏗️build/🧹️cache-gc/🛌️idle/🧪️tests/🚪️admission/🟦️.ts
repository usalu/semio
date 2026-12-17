/** 🧪️ Contract: below the disk reserve the idle collector is queued with a priority class, above it it never waits; the Rust twin reads the same schema.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {IDLE_ADMISSION_POLICY_V1,idleCollectorAdmissionPlanV1} from "../../🟦️.ts";

test("below the reserve the collector is queued with a priority class, above it it is immediate",()=>{
 expect(idleCollectorAdmissionPlanV1(true)).toEqual({immediate:false,priority:IDLE_ADMISSION_POLICY_V1.admission.belowReservePriority});
 expect(idleCollectorAdmissionPlanV1(false)).toEqual({immediate:true});
});
