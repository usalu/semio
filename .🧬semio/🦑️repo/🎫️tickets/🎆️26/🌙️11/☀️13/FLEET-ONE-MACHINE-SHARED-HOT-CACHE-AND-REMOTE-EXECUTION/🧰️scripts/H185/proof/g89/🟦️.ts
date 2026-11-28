import {expect,spyOn,test} from "bun:test";
import schema from "../g91/🔣️.json";
import {ensureCargoLockV1,type CargoLockPortV1} from "../g88/🟦️.ts";

/** ⏳️ Contract: waiting for another process that refreshes the Cargo.lock ends at `waitMaximumMilliseconds` with a typed bilingual error that names the resource and the next action; while the bound is not reached the wait goes on and reports.
 * @see ../../🧬️schema/🔣️.json `waitMaximumMilliseconds` */
const limit=schema.definitions.Policy.const.waitMaximumMilliseconds;
const request={workspaceRoot:"/w",manifest:"/w/Cargo.toml",receiptDirectory:null,language:"en" as const,offline:false,force:true};

test("a hold that never frees ends at the bound with a bilingual error naming the resource, never earlier",async()=>{
 let clock=1_000_000;const spy=spyOn(Date,"now").mockImplementation(()=>clock),lines:string[]=[],pauses:number[]=[];
 try{
  const port:CargoLockPortV1={run:async args=>args[0]==="locate-project"?{status:0,stdout:"/w/Cargo.toml\n",stderr:""}:{status:0,stdout:"",stderr:""},tryHold:async()=>null,pause:async milliseconds=>{pauses.push(milliseconds);clock+=milliseconds;},report:line=>lines.push(line)};
  const failure=await ensureCargoLockV1(request,port).then(()=>null,error=>error as Error);
  expect(failure).toBeInstanceOf(Error);
  expect(failure!.message).toContain("cargo-lock:");expect(failure!.message).toContain("Nächster Schritt");expect(failure!.message).toContain("Next:");expect(failure!.message).toContain(`${limit/1000} s`);
  expect(pauses.reduce((sum,value)=>sum+value,0),"it waited the whole bound").toBeGreaterThanOrEqual(limit);
  expect(pauses.reduce((sum,value)=>sum+value,0)-pauses.at(-1)!,"and not a poll more").toBeLessThan(limit);
  expect(lines.length,"it reported while it waited").toBeGreaterThan(1);
 }finally{spy.mockRestore();}
});

test("a hold that frees before the bound is taken",async()=>{
 let clock=1_000_000,polls=0;const spy=spyOn(Date,"now").mockImplementation(()=>clock);
 try{
  const port:CargoLockPortV1={run:async args=>args[0]==="locate-project"?{status:0,stdout:"/w/Cargo.toml\n",stderr:""}:{status:0,stdout:"",stderr:""},tryHold:async()=>++polls<4?null:{release(){}},pause:async milliseconds=>{clock+=milliseconds;},report:()=>undefined};
  await ensureCargoLockV1(request,port);
  expect(polls).toBe(4);
 }finally{spy.mockRestore();}
});
