import {test,expect} from "bun:test";
import Ajv from "ajv";
import cases from "./disk-watermark-contract.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json" with {type:"json"};
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts";

test("authored disk policy and strict refusals match independent JSON Schema",()=>{
 const oracle=new Ajv({strict:false}).compile(schema);
 for(const row of cases.cases){const value=structuredClone(policy) as any;
  if(row.mutation==="admission.extra")value.admission.extra=1;
  else if(row.mutation==="delete admission.hostEmergencyBytes")delete value.admission.hostEmergencyBytes;
  else if(row.mutation==="admission.hostEmergencyBytes=-1")value.admission.hostEmergencyBytes=-1;
  else if(row.mutation==="floor.extra")value.floor.extra=1;
  else if(row.mutation==="images.extra")value.images.extra=1;
  else if(row.mutation==="floor.sparseImages.0.extra")value.floor.sparseImages[0].extra=1;
  else if(row.mutation!=="none")throw Error(row.mutation);
  expect(oracle(value),row.name).toBe(row.valid);expect(validateJsonSchemaSubset(schema,value,schema).length===0,row.name).toBe(row.valid);
 }
 expect(policy.admission.hostEmergencyBytes).toBe(4294967296);
});
