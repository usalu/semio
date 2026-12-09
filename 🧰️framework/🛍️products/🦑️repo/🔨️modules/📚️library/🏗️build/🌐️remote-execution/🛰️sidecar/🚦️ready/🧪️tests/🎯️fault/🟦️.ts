import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import boundary from"./🔣️.json"with{type:"json"};
import{faultOfV1,readyFaultLineV1}from"../../🟦️.ts";

/** 🎯️ The first error line of a failed stage survives in the typed `fault` field of `ready.json`, whatever follows it; the cases are shared with `🐍️.py`, which ranks the same lines with the schema's own patterns.
 * @see ./🐍️.py */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
for(const row of boundary.cases)test(row.name,()=>{
 expect(readyFaultLineV1(row.lines).fault??null).toBe(row.fault);
 const directory=mkdtempSync(join(tmpdir(),"fault-"));scratch.push(directory);
 const log=join(directory,"stage.log");writeFileSync(log,row.lines.join("\n")+"\n");
 expect(faultOfV1(log).fault??null).toBe(row.fault);
});
test("a ready.json that carries a fault is valid and the field is closed to non-strings",()=>{
 const doc={version:1,origin:"g1-m17",host:"h",platform:"macos",pid:1,state:"backoff",digest:"0".repeat(64),ready:false,stage:"repo-mcp",stageIndex:2,stageCount:5,attempts:75,exit:1,refusal:null,reason:null,peakMegabytes:null,tail:[],fault:"Internal error: x",nextAttemptMs:null,readyMs:null,startedMs:1,updatedMs:1};
 expect(validateJsonSchemaSubset((schema as any).definitions.Status,doc,schema as any)).toEqual([]);
 expect(validateJsonSchemaSubset((schema as any).definitions.Status,{...doc,fault:3},schema as any).length).toBeGreaterThan(0);
});
