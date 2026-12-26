/** 🧷️ Contract: a land policy its schema refuses (a replica that holds half of a change) fails the landing request that needs it, never the start of the worker, so the build agent and its readiness loop keep running.
 * @see ../../👷️remote-worker/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {readLandPolicyV1} from "../../🟦️.ts";
import {landWorkerOverlayV1} from "../../👷️remote-worker/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const ajv=new Ajv({strict:false,allowUnionTypes:true});

test("an unreadable policy refuses the request, not the construction of the overlay port, as judged by the in-repo validator and Ajv",async()=>{
 for(const row of fixture.cases){
  const value:Record<string,unknown>={...policy};
  for(const key of row.drop)delete value[key];
  expect(ajv.validate({definitions:schema.definitions,$ref:"#/definitions/Policy"},value),row.name).toBe(row.valid);
  if(row.valid){expect(()=>readLandPolicyV1(value),row.name).not.toThrow();continue;}
  const port=landWorkerOverlayV1("/nonexistent",{},()=>readLandPolicyV1(value));
  await expect(port({nonce:"0".repeat(32),entries:[],read:async()=>new Uint8Array()} as never),row.name).rejects.toThrow("land-policy-invalid");
 }
});
