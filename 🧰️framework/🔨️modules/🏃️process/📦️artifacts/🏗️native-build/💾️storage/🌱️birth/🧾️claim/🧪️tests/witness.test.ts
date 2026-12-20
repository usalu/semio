import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import storage from "../../../🧬️schema/🔣️.json";
import fixture from "./witness.json";
import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("closed recovered witness agrees with Ajv",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(storage);ajv.addSchema(schema);const validate=ajv.getSchema(schema.$id+"#/definitions/RecoveredWitness");expect(validate).toBeDefined();
 const cases=[fixture.witness,...fixture.invalid.map(kind=>{const row=structuredClone(fixture.witness) as any;if(kind==="extra")row.extra=true;else if(kind==="digest")row.sidecarSha256="bad";else if(kind==="identity")row.root.ino=4;else if(kind==="request")row.request.allocation="bad";else delete row.parent;return row;})];
 for(const [index,row] of cases.entries()){const expected=index===0;expect(validate!(row)).toBe(expected);expect(validateJsonSchemaSubset((schema.definitions as any).RecoveredWitness,row,schema,[storage]).length===0).toBe(expected);}
});
