/** ⏳️ Contract: the test files of a landing gate queue for capacity as one caller. A file that waits longer than the old 120 s bound is not dropped (scaled down here: far longer than the per-file bound that used to apply), every file asks from the place the gate took when its first file asked, what a file waited is taken from what is left for the next, the wait says where it stands in both languages while it lasts, a file that waits long is offered to the fleet and a verdict ends its local wait without a failure, and a spent deadline reports the file and every later one expired without starting it.
 * @see ../../🔬️gates/🟦️.ts
 * @see ../../⏳️grant-wait/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landTestFilesV1,type LandTestRequestV1} from "../../🔬️gates/🟦️.ts";

type Run=NonNullable<NonNullable<Parameters<typeof landTestFilesV1>[1]>["run"]>;
type Ports={run:{capacityWaitMs:number|null;capacityQueuedSinceMs:number;capacitySignal:AbortSignal}};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-queue-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const sleep=(milliseconds:number)=>new Promise(accept=>setTimeout(accept,milliseconds));
const document=(file:string,status="passed")=>JSON.stringify({version:1,status:status==="passed"?"passed":"incomplete",files:[{file,status}]},null,2).split("\n");
const rule={deadlineMilliseconds:1500,progressMilliseconds:40,offloadAfterMilliseconds:100000};

test("a file waits past the old per-file bound and still runs; every file asks from the place of the first, and what a file waited is no longer available to the next",scratch(async directory=>{
 const given:Ports[]=[],stamps:number[]=[],run=(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,out:(line:string)=>void,ports:unknown)=>{
  given.push(ports as Ports);const file=args.at(-1)!;stamps.push(Date.now());
  process.stderr.write("[capacity] waiting 0s for test-file: swap is crowded (need 512 MB; 1 ahead); behind semio-framework-3d-testing-support\n");
  await sleep(file==="a.ts"?300:100);
  process.stderr.write("[capacity] admitted test-file: 1 job(s), 512 MB reserved\n");
  for(const line of document(file))out(line);
  return 0;
 }) as unknown as Run;
 const outcome=await landTestFilesV1({overlay:directory,files:["a.ts","b.ts"]},{run,grantWait:{...rule,deadlineMilliseconds:1500}});
 expect(outcome.passed).toBe(true);expect(outcome.expired).toEqual([]);expect(given).toHaveLength(2);
 expect(given[0]!.run.capacityQueuedSinceMs).toBe(given[1]!.run.capacityQueuedSinceMs);
 expect(given[0]!.run.capacityQueuedSinceMs).toBeLessThanOrEqual(stamps[0]!);
 expect(given[0]!.run.capacityWaitMs).toBe(1500);
 expect(given[1]!.run.capacityWaitMs).toBeLessThan(1500-250);expect(given[1]!.run.capacityWaitMs).toBeGreaterThan(1500-1000);
 expect(given.every(ports=>ports.run.capacitySignal.aborted===false)).toBe(true);
}));

test("while a file waits the gate says where it stands, in both languages, with the position and holders of the capacity line, and stops saying it when the wait ends",scratch(async directory=>{
 for(const language of ["en","de"] as const){
  const notices:string[]=[],run=(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,out:(line:string)=>void)=>{
   process.stderr.write("[capacity] "+(language==="en"?"waiting 3s for":"wartet seit 3 s auf")+" test-file: swap is crowded (need 512 MB; 2 running, 1 ahead); behind semio-framework-3d-testing-support\n");
   await sleep(260);
   process.stderr.write("[capacity] "+(language==="en"?"admitted":"zugelassen")+" test-file: 1 job(s)\n");
   await sleep(120);
   for(const line of document(args.at(-1)!))out(line);
   return 0;
  }) as unknown as Run,request:LandTestRequestV1={overlay:directory,files:["a.ts"],language,notice:line=>notices.push(line)};
  const outcome=await landTestFilesV1(request,{run,grantWait:rule});
  expect(outcome.passed).toBe(true);
  const said=notices.filter(line=>line.startsWith("tests:"));
  expect(said.length).toBeGreaterThanOrEqual(2);expect(said.length).toBeLessThan(10);
  expect(said[0]).toContain("a.ts (1/1)");expect(said[0]).toContain("1 ahead");expect(said[0]).toContain("semio-framework-3d-testing-support");
  expect(said[0]).toContain(language==="en"?"waits for a capacity grant":"wartet auf eine Kapazitätszusage");
 }
}));

test("a file that waited long is offered to the fleet once; its verdict ends the local wait without a failure, and a refusal of the fleet keeps the wait",scratch(async directory=>{
 const stopped:boolean[]=[],run=(async(_root:string,_args:readonly string[],_environment:NodeJS.ProcessEnv,_out:(line:string)=>void,ports:unknown)=>{
  const signal=(ports as Ports).run.capacitySignal;
  process.stderr.write("[capacity] waiting 3s for test-file: memory pressure is raised (need 512 MB; 1 ahead)\n");
  await new Promise<void>(accept=>signal.addEventListener("abort",()=>{stopped.push(true);accept();},{once:true}));
  return 3;
 }) as unknown as Run,asked:string[]=[];
 const offload:NonNullable<LandTestRequestV1["offload"]>=async file=>{asked.push(file);return {kind:"verdict",worker:"mac-7",seconds:2,passed:true,lines:["a.ts: passed"]};};
 const outcome=await landTestFilesV1({overlay:directory,files:["a.ts"],offload},{run,grantWait:{...rule,offloadAfterMilliseconds:60}});
 expect(asked).toEqual(["a.ts"]);expect(stopped).toEqual([true]);
 expect(outcome.passed).toBe(true);expect(outcome.failures).toEqual([]);expect(outcome.expired).toEqual([]);
 expect(outcome.lines[0]).toContain("fleet worker mac-7");expect(outcome.lines).toContain("a.ts: passed");
 const failing=await landTestFilesV1({overlay:directory,files:["a.ts"],offload:async()=>({kind:"verdict",worker:"mac-7",seconds:2,passed:false,lines:["a.ts: failed"],failures:[{file:"a.ts",names:["t"],detail:"d"}]})},{run,grantWait:{...rule,offloadAfterMilliseconds:60}});
 expect(failing.passed).toBe(false);expect(failing.failures?.map(row=>row.file)).toEqual(["a.ts"]);
 const refusals:string[]=[],refused=await landTestFilesV1({overlay:directory,files:["a.ts"],offload:async file=>{refusals.push(file);return {kind:"unavailable",reason:"no-idle-machine",detail:""};}},{run:(async(_root:string,_args:readonly string[],_environment:NodeJS.ProcessEnv,_out:(line:string)=>void,ports:unknown)=>{process.stderr.write("[capacity] waiting 3s for test-file: memory pressure is raised\n");await new Promise<void>(accept=>(ports as Ports).run.capacitySignal.addEventListener("abort",()=>accept(),{once:true}));return 3;}) as unknown as Run,grantWait:{...rule,deadlineMilliseconds:400,offloadAfterMilliseconds:60}});
 expect(refusals).toEqual(["a.ts"]);expect(refused.passed).toBe(false);expect(refused.expired?.map(row=>row.file)).toEqual(["a.ts"]);
}));

test("a spent deadline reports the waiting file and every later file expired with the wait named, starts nothing more, and a file that runs long never spends it",scratch(async directory=>{
 const calls:string[]=[],run=(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,out:(line:string)=>void,ports:unknown)=>{
  const file=args.at(-1)!;calls.push(file);
  if(file==="long.ts"){await sleep(500);for(const line of document(file))out(line);return 0;}
  process.stderr.write("[capacity] waiting 1s for test-file: swap is crowded (need 512 MB; 3 ahead)\n");
  await new Promise<void>(accept=>(ports as Ports).run.capacitySignal.addEventListener("abort",()=>accept(),{once:true}));
  return 3;
 }) as unknown as Run;
 const outcome=await landTestFilesV1({overlay:directory,files:["long.ts","stuck.ts","later.ts","last.ts"]},{run,grantWait:{...rule,deadlineMilliseconds:300}});
 expect(calls).toEqual(["long.ts","stuck.ts"]);
 expect(outcome.passed).toBe(false);expect(outcome.failures).toEqual([]);
 expect(outcome.expired?.map(row=>row.file)).toEqual(["stuck.ts","later.ts","last.ts"]);
 expect(outcome.expired![0]!.holder).toContain("3 ahead");expect(outcome.expired![1]!.holder).toContain("3 ahead");
}));

test("a landing check without a deadline queues without a bound, keeps saying where it stands past any former deadline, and only a cancellation ends it",scratch(async directory=>{
 const given:Ports[]=[],notices:string[]=[],stop=new AbortController(),run=(async(_root:string,_args:readonly string[],_environment:NodeJS.ProcessEnv,_out:(line:string)=>void,ports:unknown)=>{
  given.push(ports as Ports);
  process.stderr.write("[capacity] waiting 3s for test-file: swap is crowded (need 512 MB; 1 ahead); behind holder-9\n");
  await new Promise<void>(accept=>(ports as Ports).run.capacitySignal.addEventListener("abort",()=>accept(),{once:true}));
  return 3;
 }) as unknown as Run,{deadlineMilliseconds:_dropped,...open}=rule;
 setTimeout(()=>stop.abort(),400);
 const outcome=await landTestFilesV1({overlay:directory,files:["a.ts","b.ts"],signal:stop.signal,notice:line=>notices.push(line)},{run,grantWait:open});
 expect(given[0]!.run.capacityWaitMs).toBeNull();expect(outcome.expired).toEqual([]);expect(outcome.passed).toBe(false);
 const said=notices.filter(line=>line.startsWith("tests:"));
 expect(said.length).toBeGreaterThanOrEqual(2);expect(said.every(line=>line.includes("without a deadline"))).toBe(true);expect(said.some(line=>line.includes("holder-9"))).toBe(true);
}));
