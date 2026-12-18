import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {loadProductFunctionsSyncV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import {cacheArgumentsV1,runCasCollectionPhasesV1,runCacheDedupePhaseV1} from "../⌨️command/🟦️.ts";
import schema from "./pressure-adoption.schema.json";
import cases from "./pressure-adoption.json";
import pressureCases from "./pressure-dedupe.json";
import pressureSchema from "./pressure-dedupe.schema.json";

test("targeted recovery skips adoption and retains the collection phase",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of cases){
  const parsed=cacheArgumentsV1(row.args),oracle=db.query("select case when ?1 is null and ?2 is null then 1 else 0 end as adopt").get(parsed.reclaimBytes??null,parsed.reclaimFiles??null) as {adopt:number};
  expect(Boolean(oracle.adopt),row.name).toBe(row.adopt);
  const calls:string[]=[],controller=new AbortController();
  const result=await runCasCollectionPhasesV1(parsed,controller.signal,async()=>{calls.push("adopt");return "adopted";},async()=>{calls.push("collect");return "collected";});
  expect(calls,row.name).toEqual(row.adopt?["adopt","collect"]:["collect"]);
  expect(result).toEqual({adoption:row.adopt?"adopted":null,collection:"collected"});
 }}finally{db.close();}
});

test("cancellation prevents the next phase",async()=>{
 const controller=new AbortController(),calls:string[]=[];
 await expect(runCasCollectionPhasesV1(cacheArgumentsV1(["gc"]),controller.signal,async()=>{calls.push("adopt");controller.abort();},async()=>{calls.push("collect");})).rejects.toBeDefined();
 expect(calls).toEqual(["adopt"]);
});

test("targeted recovery skips automatic dedupe and proceeds to host collection",async()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  const parsed=cacheArgumentsV1(row.args),calls:string[]=[];
  const oracle=db.query("select case when ?1 is null and ?2 is null then 1 else 0 end as run").get(parsed.reclaimBytes??null,parsed.reclaimFiles??null) as {run:number};
  expect(Boolean(oracle.run),row.name).toBe(row.adopt);
  const code=await runCacheDedupePhaseV1(parsed,async()=>{calls.push("dedupe");return 7;});
  calls.push("host");
  expect(calls,row.name).toEqual(row.adopt?["dedupe","host"]:["host"]);
  expect(code,row.name).toBe(row.adopt?7:0);
 }}finally{db.close();}
});

test("the command reaches host collection after skipping targeted dedupe",async()=>{
 for(const row of cases){
  const calls:string[]=[];
  const {runCacheLedgerCommandV1:run}=loadProductFunctionsSyncV1(new URL("../⌨️command/🟦️.ts",import.meta.url),["runCacheLedgerCommandV1"],{cacheArgumentsV1:(args:readonly string[])=>cacheArgumentsV1(args),resolveLanguageV1:()=>({language:"en"}),CATALOG_LANGUAGES_V1:{},INODE_PRESSURE_V1:{environment:"NOT_SET"},machineTotalV1:async()=>({bytes:1,source:"test"}),collectCacheV1:async()=>{calls.push("workspace");return {machine:{},sizeUpdates:{},failed:[]};},cacheDedupePressedV1:()=>true,runCacheDedupePhaseV1,runDedupeV1:async()=>{calls.push("dedupe");return 0;},collectHostStoreV1:async()=>{calls.push("host");return undefined;},collectMachineBoundsOfCommandV1:async()=>{calls.push("bounds");return undefined;}});
  const code=await run(row.args,{ledger:{areas:[]},workspace:"/fixture",environment:{},machinePolicy:{},leaseDirectory:"/fixture/leases",write:()=>{}},{signal:new AbortController().signal});
  expect(code,row.name).toBe(0);expect(calls,row.name).toEqual(row.adopt?["workspace","dedupe","host","bounds"]:["workspace","host","bounds"]);
 }
});

test("host pressure skips optional dedupe before host recovery",async()=>{
 expect(new Ajv().validate(pressureSchema,pressureCases)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of pressureCases){
  const oracle=db.query("select ?1 = 0 as run").get(row.pressureBytes) as {run:number};expect(Boolean(oracle.run),row.name).toBe(row.dedupe);
  const calls:string[]=[];const code=await runCacheDedupePhaseV1(cacheArgumentsV1(["gc"]),async()=>{calls.push("dedupe");return 7;},row.pressureBytes);calls.push("host");
  expect(calls,row.name).toEqual(row.dedupe?["dedupe","host"]:["host"]);expect(code).toBe(row.dedupe?7:0);
 }}finally{db.close();}
});

test("the command reaches host recovery when physical pressure is measured",async()=>{
 for(const row of pressureCases){
  const calls:string[]=[];
  const {runCacheLedgerCommandV1:run}=loadProductFunctionsSyncV1(new URL("../⌨️command/🟦️.ts",import.meta.url),["runCacheLedgerCommandV1"],{cacheArgumentsV1:(args:readonly string[])=>cacheArgumentsV1(args),resolveLanguageV1:()=>({language:"en"}),CATALOG_LANGUAGES_V1:{},INODE_PRESSURE_V1:{environment:"NOT_SET"},machineTotalV1:async()=>({bytes:1,source:"test"}),collectCacheV1:async()=>{calls.push("workspace");return {machine:{pressureBytes:row.pressureBytes},sizeUpdates:{},failed:[]};},cacheDedupePressedV1:()=>true,runCacheDedupePhaseV1,runDedupeV1:async()=>{calls.push("dedupe");return 0;},collectHostStoreV1:async(_context:unknown,_ledger:unknown,_language:unknown,parsed:ReturnType<typeof cacheArgumentsV1>,_ports:unknown,_updates:unknown,pressure:number)=>{await runCasCollectionPhasesV1(parsed,new AbortController().signal,async()=>{calls.push("adopt");},async()=>{calls.push("collect");},pressure);return undefined;},collectMachineBoundsOfCommandV1:async()=>{calls.push("bounds");return undefined;}});
  const code=await run(["gc"],{ledger:{areas:[]},workspace:"/fixture",environment:{},machinePolicy:{},leaseDirectory:"/fixture/leases",write:()=>{}},{signal:new AbortController().signal});
  expect(code,row.name).toBe(0);expect(calls,row.name).toEqual(row.dedupe?["workspace","dedupe","adopt","collect","bounds"]:["workspace","collect","bounds"]);
 }
});

test("host pressure skips adoption and dedupe while retaining collection",async()=>{
 const db=new Database(":memory:");
 try{for(const row of pressureCases){
  const oracle=db.query("select ?1 = 0 as run").get(row.pressureBytes) as {run:number};expect(Boolean(oracle.run),row.name).toBe(row.dedupe);
  const calls:string[]=[],signal=new AbortController().signal,parsed=cacheArgumentsV1(["gc"]);
  await runCacheDedupePhaseV1(parsed,async()=>{calls.push("dedupe");return 0;},row.pressureBytes);
  const result=await runCasCollectionPhasesV1(parsed,signal,async()=>{calls.push("adopt");return 1;},async()=>{calls.push("collect");return 2;},row.pressureBytes);
  expect(calls,row.name).toEqual(row.dedupe?["dedupe","adopt","collect"]:["collect"]);expect(result).toEqual({adoption:row.dedupe?1:null,collection:2});
 }}finally{db.close();}
});
