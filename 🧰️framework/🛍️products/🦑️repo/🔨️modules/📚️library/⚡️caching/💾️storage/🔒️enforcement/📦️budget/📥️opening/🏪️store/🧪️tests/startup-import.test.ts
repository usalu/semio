import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./startup-import.json";

test("root dependency startup loads the real cache store owner and its funded route",async()=>{
 const schema={type:"object",additionalProperties:false,required:["version","required"],properties:{version:{const:1},required:{type:"array",minItems:1,items:{type:"string"},uniqueItems:true}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const owner=await import("../🟦️.ts");
 for(const name of fixture.required)expect(typeof (owner as Record<string,unknown>)[name],name).toBe("function");
});
