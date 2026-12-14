/** 🧪️ Source and executable proof refusals retain only safe structured facts. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {schedulerProofResultV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("scheduler proof classifies the neutral corpus",()=>{
 const valid=new Ajv({strict:true,allowUnionTypes:true}).compile(fixture.schema),expected="a".repeat(64),other="b".repeat(64),expand=(value:string)=>value==="same"?expected:value==="other"?other:value==="none"?null:value;
 for(const row of fixture.cases){expect(valid(row),row.name).toBe(true);const result=schedulerProofResultV1(expected,row.source==="same"?expected:other,{status:row.status,stdout:expand(row.stdout)??"",error:row.error===null?undefined:{code:row.error}});expect(result.reason as unknown,row.name).toBe(row.reason);expect(result.observed,row.name).toBe(expand(row.observed));expect(JSON.stringify(result),row.name).not.toContain("secret content");}
});

test("the owner refuses changed source and missing executables with safe facts",async()=>{
 const {requireSchedulerSourceProofV1}=await import("../../🟦️.ts"),expected="a".repeat(64),other="b".repeat(64),missing="scheduler-does-not-exist";
 expect(()=>requireSchedulerSourceProofV1(missing,expected,other)).toThrow(`"reason":"source-changed","expected":"${expected}","observed":"${other}"`);
 expect(()=>requireSchedulerSourceProofV1(missing,expected,expected)).toThrow(`"reason":"execution-failed","expected":"${expected}","observed":null,"status":null`);
});
