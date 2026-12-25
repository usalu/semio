/** 🧪️ Contract: below the disk reserve the idle collector is queued with a priority class, above it it never waits; the Rust twin reads the same schema.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import {IDLE_ADMISSION_POLICY_V1,idleCollectorAdmissionPlanV1,imageReclaimReasonTextV1,imageReclaimVerdictV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import verdicts from "./🧫️verdicts.json" with {type:"json"};

test("below the reserve the collector is queued with a priority class, above it it is immediate",()=>{
 expect(idleCollectorAdmissionPlanV1(true)).toEqual({immediate:false,priority:IDLE_ADMISSION_POLICY_V1.admission.belowReservePriority});
 expect(idleCollectorAdmissionPlanV1(false)).toEqual({immediate:true});
});

test("every reason of a verdict has its sentence in each language, and the policy equals its schema",()=>{
 expect(new Ajv({strict:false}).validate(schema,IDLE_ADMISSION_POLICY_V1)).toBe(true);
 for(const row of verdicts){
  const{reason}=imageReclaimVerdictV1(row.input);
  if(reason===null)continue;
  const en=imageReclaimReasonTextV1(reason,"en"),de=imageReclaimReasonTextV1(reason,"de");
  expect(en).not.toBe(de);expect(imageReclaimReasonTextV1(reason,"both")).toBe(en+" / "+de);
 }
});
