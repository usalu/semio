import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./cleanup-safety.json";
import schema from "./cleanup-safety.schema.json";

test("publication cleanup safety vectors have a closed schema",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(cases)).toBe(true);
 expect(validate({...cases,cases:[{...cases.cases[0],unexpected:true}]})).toBe(false);
});
