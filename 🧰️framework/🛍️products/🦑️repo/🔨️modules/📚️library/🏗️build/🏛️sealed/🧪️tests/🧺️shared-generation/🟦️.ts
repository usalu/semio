/** 🧺️ Contract: one start leads one read generation, not one capture per entry. Every promotion of one start (the door and each kernel) reads the same generation, the kernels are promoted in parallel up to `promotion.verify.stageParallel`, and a snapshot captured inside a generation is stamped with the instant the generation began to read, never with the later instant its own capture began, so a waiter that adopts it never gets bytes older than the tree it started with.
 * @see ../../🚦️trampoline/🟦️.ts `promoteBatchV1`, ../../📤️promotion/🟦️.ts `capturedAtMs` */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,rmSync,writeFileSync}from"node:fs";
import{promoteBatchV1}from"../../🚦️trampoline/🟦️.ts";
import{readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import policyData from"../../🔣️.json"with{type:"json"};
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

test("a batch promotes every entry once, never more than the limit at a time, and keeps the order and the failures of its entries",async()=>{
 for(const limit of[1,2,4,9]){
  let inFlight=0,peak=0;const started:string[]=[];
  const results=await promoteBatchV1(["a","b","c","d","e","f"],async path=>{started.push(path);inFlight++;peak=Math.max(peak,inFlight);await pause(path==="c"?30:5);inFlight--;if(path==="d")throw Error("d failed");return path.toUpperCase();},limit);
  expect(started.sort()).toEqual(["a","b","c","d","e","f"]);
  expect(peak,"limit "+limit).toBeLessThanOrEqual(limit);
  if(limit>1)expect(peak,"entries overlap when the limit allows it").toBeGreaterThan(1);
  expect(results.map(row=>"value" in row?row.value:"error:"+(row.error as Error).message)).toEqual(["A","B","C","error:d failed","E","F"]);
 }
 expect(await promoteBatchV1([],async()=>1,4)).toEqual([]);
 for(const invalid of [NaN,0,-1,1.5]){
  expect(await promoteBatchV1(["a","b"],async path=>path,invalid)).toEqual([{value:"a"},{value:"b"}]);
 }

});

test("the shipped policy gives the batch a bound in the schema: promotion.verify.stageParallel",()=>{expect(policyData.promotion.verify.stageParallel).toBeGreaterThanOrEqual(1);expect(policyData.promotion.verify.stageParallel).toBeLessThanOrEqual(16);});

test("one inherited grant promotes the door and every kernel serially with one read generation and start time",async()=>{
 const{startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=makeFixtureWorkspaceV1("A");roots.push(root);
 const generationOf:unknown[]=[],starts=new Set<unknown>(),entries:string[]=[],exit=process.exitCode;let inFlight=0,peak=0;
 try{
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],{SEMIO_REPO_SEAL:"sealed",SEMIO_HOST_CAPACITY_GRANT:"fixture-root"},{promote:async(_root,entry,_environment,_write,_stage,generation,_demand,startedAtMs)=>{
   generationOf.push(generation);starts.add(startedAtMs);entries.push(entry);inFlight++;peak=Math.max(peak,inFlight);await pause(20);inFlight--;
   const store=sealedEntryOfV1(root,entry);mkdirSync(store.directory,{recursive:true});writeFileSync(store.pointer,JSON.stringify({version:1,entry,digest:"a".repeat(64),loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:Date.now(),previous:[]}));
   return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(entries.length).toBeGreaterThan(2);
  const rounds:unknown[][]=[];entries.forEach((entry,index)=>{if(entry===entries[0])rounds.push([]);rounds[rounds.length-1]!.push(generationOf[index]);});
  for(const round of rounds){expect(new Set(round).size,"every promotion of one round reads the one generation").toBe(1);expect(round[0]).toBeDefined();}
  expect(new Set(rounds.map(round=>round[0])).size,"a new round of the coherence loop reads a new generation").toBe(rounds.length);
  expect(rounds[0]!.length,"the first round promotes the door and every kernel").toBeGreaterThan(2);
  expect(starts.size,"every promotion shares the start of the command").toBe(1);expect(typeof [...starts][0]).toBe("number");
  expect(peak,"the inherited grant funds one capture at a time").toBe(1);
 }finally{process.exitCode=exit??0;}
});

test("a snapshot captured inside a generation is stamped with the instant the generation began, so a command that began later never adopts it",async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1),generationStartedMs=Date.now()-60_000,options={policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1};
 const first=await resolveSealedImplementationV1(root,entry,{...options,generation:true,generationStartedMs});
 expect(readSealedReceiptV1(entry,first.pointer.digest)?.capturedAtMs,"the receipt names the generation start").toBe(generationStartedMs);
 setFixtureTreeV1(root,"B");
 const later=await resolveSealedImplementationV1(root,entry,{...options,generation:true,generationStartedMs:Date.now()-30_000,commandStartedMs:Date.now()-45_000});
 expect(["promoted","refreshed"],"a snapshot from before the command began is not adopted").toContain(later.status);
});

test("a current command recaptures a byte-identical door from before its start",async()=>{
 const{startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=makeFixtureWorkspaceV1("A");roots.push(root);
 const store=sealedEntryOfV1(root,fixtureEntryV1),environment={SEMIO_REPO_SEAL:"sealed",SEMIO_LANGUAGE:"en"},exit=process.exitCode;
 const options={policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,environment};
 const first=await resolveSealedImplementationV1(root,store,{...options,current:true,generation:true,generationStartedMs:Date.now()-60_000});
 expect(readSealedReceiptV1(store,first.pointer.digest)?.exactSource).toBe(true);
 const before=Date.now();
 let doorCaptures=0;
 try{
  await startImplementationV1(root,["repo","run","repo-mcp:install"],environment,{entry:fixtureEntryV1,policy:testPolicyV1,promotionCapacity:async(admitted,_write,signal,work)=>work(admitted,signal!),promote:async(_root,_entry,_environment,_write,_stage,_generation,demand,commandStartedMs)=>{
   doorCaptures++;
   return resolveSealedImplementationV1(root,store,{...options,signal:demand?.signal,current:demand?.current,commandStartedMs});
  }});
  expect(doorCaptures).toBe(1);
  expect(readSealedReceiptV1(store,first.pointer.digest)?.capturedAtMs).toBeGreaterThanOrEqual(before);
  expect(process.exitCode??0).toBe(0);
 }finally{process.exitCode=exit??0;}
});
