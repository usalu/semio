import {expect,test} from "bun:test";
import Ajv from "ajv";
import vectors from "./test-file-pool-policy-dec13.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json" with {type:"json"};
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json" with {type:"json"};
import {validateTestFileDocumentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts";
const ajv=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});
for(const row of vectors.cases)test(row.name,()=>{
 const candidate=structuredClone(policy);
 if("path" in row){
  const parts=row.path.split("."),key=parts.pop()!,parent=parts.reduce<any>((value,part)=>value[part],candidate);
  if("remove" in row)delete parent[key];else parent[key]=row.value;
 }
 expect(ajv(candidate),JSON.stringify(ajv.errors?.[0])).toBe(row.valid);
 expect(validateTestFileDocumentV1("Policy",candidate).length===0).toBe(row.valid);
});
