/** 🧮️ Stage memory admission starts the post-link stages of a component run only into the memory the job holds and the host has. An independent Python oracle reads the same admission policy and checks every verdict and every replayed scenario. */
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import postLinkSchema from "../../../🎟️admission/🛠️post-link/🧬️schema/🔣️.json";
import {STAGE_MEMORY_POLICY_V1,acquireOptimizerMemoryV1,createStageMemoryV1,decideStageMemoryV1,stageMemoryBytesV1,stageMemoryPeaksV1,type StageMemoryHostV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import corpus from "./🔣️.json";
import corpusSchema from "./🧬️schema/🔣️.json";

const oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),admissionFile=fileURLToPath(new URL("../../../🎟️admission/🧬️schema/🔣️.json",import.meta.url)),corpusFile=fileURLToPath(new URL("./🔣️.json",import.meta.url)),MEBI=1048576;
type CaseInputV1=(typeof corpus.cases)[number]["input"];
const decide=(input:CaseInputV1)=>{const verdict=decideStageMemoryV1({...input,host:input.host as StageMemoryHostV1});return{admitted:verdict.admitted,held:verdict.held.map(row=>row.reason)};};
const replay=(scenario:(typeof corpus.scenarios)[number])=>{
 const waiting=scenario.stages.map((_,index)=>index);let running:{end:number;index:number}[]=[],now=0,maxConcurrent=0,peakBytes=0,sharedBytes=0;
 while(waiting.length||running.length){
  const verdict=decideStageMemoryV1({budgetBytes:scenario.budgetBytes,allowanceBytes:scenario.allowanceBytes,running:running.map(row=>scenario.stages[row.index]!.predictedBytes),waiters:waiting.map(index=>scenario.stages[index]!.predictedBytes),waitedMilliseconds:waiting.map(()=>now),host:scenario.host as StageMemoryHostV1});
  const started=verdict.admitted.map(index=>waiting[index]!);
  for(const index of started){waiting.splice(waiting.indexOf(index),1);running.push({end:now+scenario.stages[index]!.durationMs,index});}
  maxConcurrent=Math.max(maxConcurrent,running.length);peakBytes=Math.max(peakBytes,running.reduce((sum,row)=>sum+scenario.stages[row.index]!.predictedBytes,0));
  if(running.length>1)sharedBytes=Math.max(sharedBytes,running.reduce((sum,row)=>sum+scenario.stages[row.index]!.predictedBytes,0));
  if(running.length){now=Math.min(...running.map(row=>row.end));running=running.filter(row=>row.end!==now);}
  else if(waiting.length&&!started.length)now+=1000;
 }
 return{maxConcurrent,peakBytes,makespanMs:now,sharedBytes};
};

test("the corpus is closed by its own schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({...corpusSchema,definitions:schema.definitions},corpus),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate({...corpusSchema,definitions:schema.definitions},{...corpus,extra:1})).toBe(false);
 expect(corpus.cases.length).toBeGreaterThanOrEqual(15);
});

test("every corpus case equals its expected verdict",()=>{
 for(const item of corpus.cases)expect<unknown>(decide(item.input),item.id).toEqual(item.expected);
});

test("every scenario of five stages equals its expected concurrency, peak and makespan, and two or more stages together never exceed the grant",()=>{
 for(const scenario of corpus.scenarios){
  const{sharedBytes,...result}=replay(scenario);
  expect(result,scenario.id).toEqual(scenario.expected);
  expect(sharedBytes,scenario.id).toBeLessThanOrEqual(scenario.allowanceBytes??scenario.budgetBytes);
 }
});

test("the verdicts and scenarios equal the independent Python oracle",()=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",oracle,admissionFile,corpusFile],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual({cases:corpus.cases.map(item=>{const verdict=decide(item.input);return{admitted:verdict.admitted,held:verdict.held};}),scenarios:corpus.scenarios.map(item=>{const{sharedBytes:_,...result}=replay(item);return result;})});
});

test("the stage estimates are the schema-declared ones, wasm-opt as the broker scales it, and a recorded peak replaces the cold estimate",()=>{
 expect(postLinkSchema.definitions.PostLinkPolicyV1.const.tools["wasm-opt"]).toMatchObject({baseMegabytes:768,megabytesPerInputMegabyte:32});
 expect(stageMemoryBytesV1("optimize",105*MEBI)).toBe((768+32*105)*MEBI);
 expect(stageMemoryBytesV1("strip-metadata",227*MEBI)).toBe(128*MEBI);
 expect(stageMemoryBytesV1("strip-metadata",512*MEBI)).toBe(128*MEBI);
 expect(stageMemoryBytesV1("transpile",10*MEBI)).toBe(STAGE_MEMORY_POLICY_V1.stages.transpile.baseMegabytes*MEBI+STAGE_MEMORY_POLICY_V1.stages.transpile.megabytesPerInputMegabyte*10*MEBI);
 expect(stageMemoryBytesV1("unheard-of",0)).toBe(STAGE_MEMORY_POLICY_V1.unknown.baseMegabytes*MEBI);
 expect(stageMemoryBytesV1("optimize",105*MEBI,[5000*MEBI])).toBeGreaterThanOrEqual(5000*MEBI);
 const key="semio-hub-norm@wasm_opt|post-link|release|bin",row={v:1 as const,key,peakRssBytes:4123*MEBI,outputBytes:0,wallMs:1,cpuMs:1,remainingMs:0,atMs:1,lines:Math.ceil(105*MEBI/1024)};
 expect(stageMemoryPeaksV1(new Map([[key,[row]],["a@b|post-link|release|bin",[{...row,peakRssBytes:1}]]]),"optimize",105*MEBI)).toEqual([4123*MEBI]);
 expect(stageMemoryPeaksV1(new Map([[key,[row]]]),"transpile",105*MEBI)).toEqual([]);
 expect(()=>stageMemoryBytesV1("optimize",-1)).toThrow();
});

test("the live ledger starts five stages two at a time under a 3 GiB grant and reports why the others wait in English and German",async()=>{
 const host:StageMemoryHostV1={totalBytes:17179869184,availableBytes:8589934592,level:"calm"},lines:string[]=[];
 const ledger=createStageMemoryV1({budgetBytes:10*1073741824,allowanceBytes:3*1073741824,host:()=>host,log:line=>lines.push(line),pollMilliseconds:5,peaks:()=>[1610612736/1.15]});
 let live=0,most=0;
 await Promise.all([0,1,2,3,4].map(index=>ledger.hold({component:`component-${index}`,stage:"optimize",inputBytes:10*MEBI},new AbortController().signal,async()=>{live++;most=Math.max(most,live);await new Promise(done=>setTimeout(done,20));live--;})));
 expect(most).toBe(2);
 expect(ledger.stats()).toMatchObject({running:0,waiting:0,peakRunning:2});
 expect(lines.some(line=>line.includes("stage optimize of component-2 is held back")&&line.includes("wird zurückgehalten"))).toBe(true);
});

test("the live ledger waits for a calm host, leaves the queue when cancelled and releases the grant when a stage fails",async()=>{
 let level:StageMemoryHostV1["level"]="danger";const host=():StageMemoryHostV1=>({totalBytes:17179869184,availableBytes:8589934592,level}),ledger=createStageMemoryV1({budgetBytes:10*1073741824,allowanceBytes:3*1073741824,host,log:()=>undefined,pollMilliseconds:5});
 let started=false;
 const waiting=ledger.hold({component:"c",stage:"transpile",inputBytes:MEBI},new AbortController().signal,async()=>{started=true;});
 await new Promise(done=>setTimeout(done,30));
 expect(started).toBe(false);
 expect(ledger.stats().waiting).toBe(1);
 level="calm";await waiting;expect(started).toBe(true);
 const controller=new AbortController();level="danger";
 const cancelled=ledger.hold({component:"c",stage:"transpile",inputBytes:MEBI},controller.signal,async()=>undefined);
 controller.abort(new Error("stop"));await expect(cancelled).rejects.toThrow("stop");
 expect(ledger.stats().waiting).toBe(0);
 level="calm";await expect(ledger.hold({component:"c",stage:"browser",inputBytes:MEBI},new AbortController().signal,async()=>{throw new Error("boom");})).rejects.toThrow("boom");
 expect(ledger.stats()).toMatchObject({running:0,waiting:0});
});

 test("optimizer waits for scoped capacity and retains it through child settlement",async()=>{
 const host:StageMemoryHostV1={totalBytes:16*1024**3,availableBytes:12*1024**3,level:"calm"};
 let grant!:(release:()=>void)=>void,release=0,started=false,finish!:()=>void,asked=0;
 const ledger=createStageMemoryV1({budgetBytes:8*1024**3,allowanceBytes:768*MEBI,host:()=>host,log:()=>undefined,reserve:async(request,bytes)=>{asked=bytes;return await new Promise<()=>void>(resolve=>{grant=resolve;});}});
 const run=ledger.hold({component:"remodel",stage:"optimize",inputBytes:70*MEBI},new AbortController().signal,async()=>{started=true;await new Promise<void>(resolve=>{finish=resolve;});});
 await Promise.resolve();expect(asked).toBe(stageMemoryBytesV1("optimize",70*MEBI));expect(started).toBe(false);
 grant(()=>release++);await Promise.resolve();await Promise.resolve();expect(started).toBe(true);expect(release).toBe(0);
 finish();await run;expect(release).toBe(1);expect(ledger.stats().running).toBe(0);
});

 test("refused and cancelled optimizer capacity never starts a child",async()=>{
 const host:StageMemoryHostV1={totalBytes:16*1024**3,availableBytes:12*1024**3,level:"calm"};
 for(const cancel of [false,true]){
  const controller=new AbortController();let started=false;
  const ledger=createStageMemoryV1({budgetBytes:8*1024**3,allowanceBytes:768*MEBI,host:()=>host,log:()=>undefined,reserve:async(_request,_bytes,signal)=>{if(cancel){controller.abort(new Error("cancelled"));signal.throwIfAborted();}throw new Error("refused");}});
  await expect(ledger.hold({component:"remodel",stage:"optimize",inputBytes:70*MEBI},controller.signal,async()=>{started=true;})).rejects.toThrow(cancel?"cancelled":"refused");
  expect(started).toBe(false);expect(ledger.stats()).toMatchObject({running:0,waiting:0});
 }
});

 test("optimizer grant refuses undersized and revoked reservations and retains revocation until owner settlement",async()=>{
 const signal=new AbortController().signal;let releases=0,settle!:()=>void;
 const onRevoked=()=>new Promise<void>(resolve=>{settle=resolve;});
 await expect(acquireOptimizerMemoryV1(2958*MEBI,signal,async()=>({release:()=>releases++,megabytes:2957}),onRevoked)).rejects.toThrow();expect(releases).toBe(1);
 await expect(acquireOptimizerMemoryV1(2958*MEBI,signal,async()=>({reason:"timeout"}),onRevoked)).rejects.toThrow();expect(releases).toBe(1);
 const revocation=new AbortController();let requested=0;
 const release=await acquireOptimizerMemoryV1(2958*MEBI,signal,async amount=>{requested=amount;return{release:()=>releases++,megabytes:amount,revoked:revocation.signal};},onRevoked);
 expect(requested).toBe(2958);revocation.abort(new Error("revoked"));release();expect(releases).toBe(1);settle();await Promise.resolve();expect(releases).toBe(2);
});
