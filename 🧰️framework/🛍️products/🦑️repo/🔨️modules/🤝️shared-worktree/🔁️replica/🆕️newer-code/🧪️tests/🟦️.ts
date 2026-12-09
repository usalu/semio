import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {needsNewerCodeV1,recoverNewerCodeV1,writeNewerCodeRecordV1,type NewerCodeRecordV1,type NewerCodeStepsV1} from "../🟦️.ts";

function steps(log:string[],failures:Record<string,number>={}):NewerCodeStepsV1{
 const step=(name:string)=>async()=>{log.push(name);if((failures[name]??0)>0){failures[name]!-=1;throw new Error(`${name} failed`);}};
 return {fetch:step("fetch"),validate:step("validate"),apply:step("apply"),settle:step("settle"),dryRun:step("dryRun"),adopt:step("adopt"),restart:step("restart")};
}

test("only an event the reader cannot validate asks for newer code",()=>{
 expect(needsNewerCodeV1("Closed fleet event required: must match exactly one oneOf branch")).toBe(true);
 expect(needsNewerCodeV1("unsupported event version 2")).toBe(true);
 expect(needsNewerCodeV1("ENOENT: no such file")).toBe(false);
});

test("the recovery runs fetch, validate, apply, settle, dry run, adopt and restart in this order and records each step",async()=>{
 const log:string[]=[],records:NewerCodeRecordV1[]=[];
 const state=await recoverNewerCodeV1({originId:"m06",reason:"Closed fleet event required",steps:steps(log),record:async record=>{records.push(record);},sleep:async()=>{}});
 expect(state).toBe("recovered");
 expect(log).toEqual(["fetch","validate","apply","settle","dryRun","adopt","restart"]);
 expect(records.at(-1)).toMatchObject({state:"recovered",attempt:1,originId:"m06"});
 expect(records.map(record=>record.step).slice(0,3)).toEqual(["fetch","validate","apply"]);
});

test("a failing step is retried after the backoff and a dry run that fails never reaches adopt or restart",async()=>{
 const log:string[]=[],records:NewerCodeRecordV1[]=[],pauses:number[]=[];
 const state=await recoverNewerCodeV1({originId:"m06",reason:"r",steps:steps(log,{dryRun:1}),record:async record=>{records.push(record);},backoff:[10,20],sleep:async milliseconds=>{pauses.push(milliseconds);}});
 expect(state).toBe("recovered");
 expect(pauses).toEqual([10]);
 expect(log.filter(name=>name==="adopt")).toHaveLength(1);
 expect(log.indexOf("adopt")).toBeGreaterThan(log.lastIndexOf("dryRun")-1);
 expect(records.find(record=>record.state==="waiting")).toMatchObject({step:"dryRun",error:"dryRun failed"});
});

test("the attempts are bounded: after the last pause the record says exhausted and restart never ran",async()=>{
 const log:string[]=[],records:NewerCodeRecordV1[]=[],pauses:number[]=[];
 const state=await recoverNewerCodeV1({originId:"m06",reason:"r",steps:steps(log,{fetch:99}),record:async record=>{records.push(record);},backoff:[1,2],sleep:async milliseconds=>{pauses.push(milliseconds);}});
 expect(state).toBe("exhausted");
 expect(log.filter(name=>name==="fetch")).toHaveLength(3);
 expect(pauses).toEqual([1,2]);
 expect(log).not.toContain("restart");
 expect(records.at(-1)).toMatchObject({state:"exhausted",attempt:3,step:"fetch",nextMs:null});
});

test("the record is written to the worktree and to the origin folder of the store",async()=>{
 const base=mkdtempSync(join(tmpdir(),"newer-code-")),record:NewerCodeRecordV1={version:1,originId:"m06",state:"waiting",attempt:1,step:"fetch",reason:"r",error:"e",atMs:1,nextMs:2};
 try{
  await writeNewerCodeRecordV1({worktree:join(base,"wt"),storeRoot:join(base,"store")},record);
  expect(JSON.parse(readFileSync(join(base,"wt",".cache","f","newer-code.json"),"utf8"))).toEqual(record);
  expect(JSON.parse(readFileSync(join(base,"store","v1","origins","m06","newer-code.json"),"utf8"))).toEqual(record);
 }finally{rmSync(base,{recursive:true,force:true});}
});
