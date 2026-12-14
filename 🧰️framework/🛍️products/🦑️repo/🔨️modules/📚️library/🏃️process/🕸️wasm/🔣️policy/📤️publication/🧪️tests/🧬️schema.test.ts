import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};

test("live and settled snapshot fixture conforms to an independent schema",()=>{
 const schema={type:"object",additionalProperties:false,required:["version","cases","liveLock","settledLock"],properties:{version:{const:1},liveLock:{type:"string"},settledLock:{type:"string"},cases:{type:"array",minItems:2,items:{type:"object",additionalProperties:false,required:["id","source","record"],properties:{id:{type:"string"},source:{enum:["live","snapshot"]},record:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
});
