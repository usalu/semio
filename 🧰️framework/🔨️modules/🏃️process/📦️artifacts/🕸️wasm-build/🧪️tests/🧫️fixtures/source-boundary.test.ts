import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import canonical from "../../../🏗️native-build/📥️source/🎟️admission/🧬️schema/🔣️.json";
import fixture from "./source-boundary.json";
import base from "./🔣️.json";
import {readWasmBuildPolicyV1} from "../../🟦️.ts";

test("Wasm policy retains and validates exact Cargo source-unit allowances",()=>{
 const ajv=new Ajv({strict:true});
 if("$id" in canonical)ajv.addSchema(canonical);
 const validate=ajv.compile(schema);
 for(const row of fixture.cases){
  const policy={...base.policy,sourceBoundary:{...base.policy.sourceBoundary,unitLimits:[row.unit]}};
  expect(validate(policy),row.id).toBe(row.valid);
  if(row.valid)expect(readWasmBuildPolicyV1({SEMIO_WASM_BUILD_POLICY:JSON.stringify(policy)},policy.cwd) as unknown).toEqual(policy);
  else expect(()=>readWasmBuildPolicyV1({SEMIO_WASM_BUILD_POLICY:JSON.stringify(policy)},policy.cwd),row.id).toThrow();
 }
});
