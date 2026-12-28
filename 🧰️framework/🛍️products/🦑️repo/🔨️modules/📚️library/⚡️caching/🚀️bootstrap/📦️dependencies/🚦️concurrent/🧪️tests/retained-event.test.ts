import {test,expect} from "bun:test";
import Ajv from "ajv";
import {concurrentEventV1,concurrentProtocolV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./retained-event.json" with {type:"json"};

test("dependency pressure events agree with the closed schema",()=>{
 const validate=new Ajv({strict:false}).addSchema(schema).getSchema(schema.$id+"#/$defs/Event")!;
 const seal=(body:object)=>({version:1,purpose:"dependency-concurrency-event",...body});
 for(const body of fixture.valid){
  expect(concurrentProtocolV1.events).toContain(body.event);
  expect(validate(seal(body)),JSON.stringify(validate.errors)).toBe(true);
  expect(concurrentEventV1(body as Parameters<typeof concurrentEventV1>[0])).toEqual(seal(body));
 }
 for(const body of fixture.invalid){
  expect(validate(seal(body))).toBe(false);
  expect(()=>concurrentEventV1(body as Parameters<typeof concurrentEventV1>[0])).toThrow();
 }
});
