import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./🔣️.json";
import cases from "./🧪️vectors.json";
import {describeOwnerArgumentsV1} from "./🟦️.ts";
test("release authoring is bound to the exact live component owner",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 for(const row of cases){const valid=validate(row.request);expect(valid).toBe(!["mode prototype","invalid id"].includes(row.name));
  let actual;try{actual=describeOwnerArgumentsV1(row.request as never)}catch{actual=null}expect(actual,row.name).toEqual(row.expected);
 }
});
