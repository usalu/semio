import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};

test("prepared publication fixture is accepted by an independent schema validator",()=>{
 const schema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:2,items:{type:"object",additionalProperties:false,required:["id","files"],properties:{id:{enum:["surface","editor"]},files:{type:"object",minProperties:1,additionalProperties:{type:"string"}}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
});
