import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./module-paths.json" with {type:"json"};
import {modulePathsPreflightV1} from "../module-paths.ts";

const read=(path:string)=>Object.hasOwn(fixture.sources,path)?Buffer.from((fixture.sources as Record<string,string>)[path]!):null;

test("chunked module findings match the independent fixture",async()=>{
 const progress:string[]=[];
 const result=await modulePathsPreflightV1("/unused",fixture.files,line=>progress.push(line),undefined,{read,batchSize:1});
 const db=new Database(":memory:");
 const expected=db.query("select json_extract(value, '$.file') as file, json_extract(value, '$.item') as item, json_extract(value, '$.line') as line, json_extract(value, '$.detail.module') as module, json_extract(value, '$.detail.target') as target from json_each(?1)").all(JSON.stringify(fixture.expected));
 expect(result.map(x=>({file:x.file,item:x.item,line:x.line,module:x.detail.module,target:x.detail.target}))).toEqual(expected);
 expect(progress).toEqual(["source paths 1/3","source paths 2/3","source paths 3/3"]);db.close();
});

test("cancellation between chunks prevents further reads",async()=>{
 const abort=new AbortController(),seen:string[]=[];
 await expect(modulePathsPreflightV1("/unused",fixture.files,()=>abort.abort(),abort.signal,{read:path=>{seen.push(path);return read(path)},batchSize:1})).rejects.toMatchObject({name:"AbortError"});
 expect(seen).not.toContain("b.rs");
});


test("preflight propagates cancellation and refuses a failed check",async()=>{
 const {preflightV1,preflightPortsV1}=await import("../🟦️.ts");
 const request={variant:"fixture",renderer:"react",profile:"release" as const};
 const controller=new AbortController();
 await expect(preflightV1("/unused",request,preflightPortsV1,()=>controller.abort(),["catalog"],controller.signal)).rejects.toMatchObject({name:"AbortError"});
 const result=await preflightV1("/unused",request,{...preflightPortsV1,withheld:async()=>{throw Error("unreadable")}},()=>{},["catalog"]);
 expect(result.findings).toMatchObject([{check:"catalog",code:"failed",severity:"refuse"}]);
});

test("the playground gate rejects a cancelled invocation",async()=>{
 const {preflightGateV1}=await import("../🚪️gate/🟦️.ts");
 const abort=new AbortController();abort.abort();
 await expect(preflightGateV1("/unused",["dev","playground","fixture","react","release"],{LANG:"en_US.UTF-8"},()=>{},undefined,abort.signal)).rejects.toMatchObject({name:"AbortError"});
});


test("the playground preflight runs only inside its admitted capacity",async()=>{
 const {admittedPreflightGateV1}=await import("../admission.ts");
 const steps:string[]=[];
 const result=await admittedPreflightGateV1("/unused",["dev","playground","fixture","react","invalid","--check"],{LANG:"en_US.UTF-8"},()=>steps.push("gate"),undefined,undefined,async body=>{steps.push("admitted");const result=await body();steps.push("released");return result});
 expect(result).toBe(2);expect(steps).toEqual(["admitted","gate","released"]);
});

test("capacity refusal never starts the playground gate",async()=>{
 const {admittedPreflightGateV1}=await import("../admission.ts");
 let started=false;
 await expect(admittedPreflightGateV1("/unused",["dev","playground","fixture","react","invalid","--check"],{LANG:"en_US.UTF-8"},()=>{started=true},undefined,undefined,async()=>{throw Error("capacity refused")})).rejects.toThrow("capacity refused");
 expect(started).toBe(false);
});
