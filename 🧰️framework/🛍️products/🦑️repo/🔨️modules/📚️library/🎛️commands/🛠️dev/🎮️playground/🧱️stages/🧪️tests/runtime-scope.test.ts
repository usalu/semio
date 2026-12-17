import {expect,test} from "bun:test";
import Ajv from "ajv";
import {withPlaygroundStageRuntimeV1} from "../🟦️.ts";
import law from "./runtime-scope.json" with {type:"json"};

test("the Original provider spans the complete stage capacity",async()=>{
 expect(new Ajv().validate({type:"array",items:{type:"object",required:["original","events"],properties:{original:{type:"boolean"},events:{type:"array",items:{type:"string"}}},additionalProperties:false}},law)).toBe(true);
 for(const row of law){const original=row.original?{}:undefined,events:string[]=[];let held=false;
  await withPlaygroundStageRuntimeV1(original,async(actual,body)=>{expect(actual).toBe(original);held=true;events.push("scope-enter");try{return await body();}finally{events.push("scope-exit");held=false;}},async actual=>{expect(actual).toBe(original);expect(held).toBe(row.original);events.push("capacity-enter");await Promise.resolve();expect(held).toBe(row.original);events.push("capacity-exit");});
  expect(events).toEqual(row.events);expect(held).toBe(false);
 }
});
