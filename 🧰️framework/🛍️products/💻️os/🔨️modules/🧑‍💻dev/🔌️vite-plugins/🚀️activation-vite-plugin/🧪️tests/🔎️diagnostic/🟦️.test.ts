import {expect,test} from "bun:test";
import Ajv from "ajv";
import expected from "./🔣️.json" with {type:"json"};
import {activationFailureDetailsV1} from "../../🏭️runtime/🔎️diagnostic/🟦️.ts";

test("activation failure details retain bounded aggregate children and causes",()=>{
 const failure=new AggregateError([new Error("publication failed",{cause:Object.assign(new Error("disk failed"),{code:"EIO"})}),new Error("deadline exceeded")],"scope failed");
 const actual=activationFailureDetailsV1(failure);
 expect(actual).toEqual(expected);
 const schema={type:"array",maxItems:16,items:{type:"object",additionalProperties:false,required:["path","name","message"],properties:{path:{type:"string"},name:{type:"string",maxLength:80},message:{type:"string",maxLength:240},code:{type:"string",maxLength:40}}}};
 expect(new Ajv().validate(schema,actual)).toBe(true);
 expect(activationFailureDetailsV1({secret:"not an Error"})).toEqual([]);
 const cycle=new AggregateError([],"x".repeat(500));cycle.errors.push(cycle);const bounded=activationFailureDetailsV1(cycle);expect(bounded.length).toBeLessThanOrEqual(16);expect(bounded[0].message.length).toBe(240);expect(bounded.length).toBe(1);
 const shared=new Error("shared"), repeated=new AggregateError([shared,shared],"repeated");expect(activationFailureDetailsV1(repeated).length).toBe(2);
 const many=new AggregateError(Array.from({length:30},(_,i)=>new Error(String(i))),"many");expect(activationFailureDetailsV1(many).length).toBe(16);
 let nested=new Error("leaf");for(let i=0;i<8;i++)nested=new Error("wrapper",{cause:nested});expect(activationFailureDetailsV1(nested).length).toBe(5);
});
