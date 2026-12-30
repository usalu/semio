import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./bim-quarantined-build.schema.json";
import vectors from "./bim-quarantined-build.vectors.json";
import {compileJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("build evidence agrees with the independent schema validator",()=>{
  const own=compileJsonSchemaSubset(schema),thirdParty=new Ajv({strict:false}).compile(schema);
  for(const vector of vectors){
    expect(own.validate(vector.value).length===0,vector.name).toBe(vector.valid);
    expect(thirdParty(vector.value),vector.name).toBe(vector.valid);
  }
});
