import {test,expect} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {AsyncLocalStorage} from "node:async_hooks";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./growth-retry.json" with {type:"json"};

for(const row of cases)test(`command growth retry: ${row.name}`,async()=>{
 const {retryDependencyCommandV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["retryDependencyCommandV1"],{});
 const diagnostics=new AsyncLocalStorage<boolean>(),first=Error("first"),second=Error("second");let runs=0,grows=0,live=false;
 const run=()=>diagnostics.run(true,async()=>{live=true;try{runs++;if(runs===1||row.secondFails)throw runs===1?first:second;}finally{live=false;}});
 const remedy=async(error:unknown)=>{if(!row.refusal)return false;expect(error).toBe(first);expect(live).toBe(false);expect(diagnostics.getStore()).toBeUndefined();grows++;return row.remedy;};
 let failure:unknown;try{await retryDependencyCommandV1(run,remedy);}catch(error){failure=error;}
 expect(failure===undefined).toBe(row.success);if(!row.success)expect(failure).toBe(row.secondFails?second:first);
 expect(runs).toBe(row.runs);expect(grows).toBe(row.grows);
});

test("only direct valid admission refusals can restart the command",async()=>{
 const {dependencyCommandAdmissionV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["dependencyCommandAdmissionV1"],{});
 const valid={version:1,purpose:"dependency-admission-refusal",scope:"🎓️teaching",neededBytes:1726738432,freeBytes:1634553856};
 expect(dependencyCommandAdmissionV1(Error("full",{cause:valid}))).toEqual({scope:valid.scope,neededBytes:valid.neededBytes,freeBytes:valid.freeBytes});
 const invalid=[{...valid,neededBytes:-1},{...valid,freeBytes:Number.MAX_SAFE_INTEGER+1},{...valid,scope:""},{...valid,version:2},{name:"NativeDirectoryCapacityExceeded",capacityBytes:1,measuredBytes:2,requestBytes:0},Error("wrapped",{cause:valid})];
 const validate=new Ajv().compile({type:"object",required:["version","purpose","scope","neededBytes","freeBytes"],properties:{version:{const:1},purpose:{const:"dependency-admission-refusal"},scope:{type:"string",minLength:1},neededBytes:{type:"integer",minimum:0,maximum:Number.MAX_SAFE_INTEGER},freeBytes:{type:"integer",minimum:0,maximum:Number.MAX_SAFE_INTEGER}}});
 expect(validate(valid)).toBe(true);for(const cause of invalid){expect(validate(cause)).toBe(false);expect(dependencyCommandAdmissionV1(Error("full",{cause}))).toBeUndefined();}
});

test("cancellation during the remedy prevents another command",async()=>{
 const {retryDependencyCommandV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["retryDependencyCommandV1"],{});let runs=0;const cancelled=Error("cancelled");
 await expect(retryDependencyCommandV1(async()=>{runs++;throw Error("full");},async()=>{throw cancelled;})).rejects.toBe(cancelled);expect(runs).toBe(1);
});

test("sync and ensure share the retry outside command diagnostics",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain("retryDependencyCommandV1(()=>withCommand(");
 expect(source.indexOf("retryDependencyCommandV1(()=>withCommand(")).toBeLessThan(source.indexOf("mode===\"ensure\"",source.indexOf("retryDependencyCommandV1(()=>withCommand(")));
 expect(source).toContain("growJavascriptDependencyImageV1(root,original,phase,refusal)");
});
