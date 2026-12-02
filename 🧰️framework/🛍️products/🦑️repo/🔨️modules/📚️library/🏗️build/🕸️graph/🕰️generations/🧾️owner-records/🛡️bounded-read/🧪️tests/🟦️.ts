import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {canonicalJsonV1,createFileLeasePortV1,createGenerationStoreV1,createNodeFilePortV1,GENERATION_POLICY_V1,readGenerationPointerV1} from "../../../🟨️.mjs";
import {loadGenerationGraphV1} from "../../../🔌️load/🟨️.mjs";
import {applyOps,createHolds,createMockHost,ringFiles,seed} from "../../../🧪️tests/🏃️world/🟦️.ts";
import {createOwnerRecordStoreV1,ownerRecordHoldsV1,renderOwnerRecordMessageV1} from "../../🟨️.mjs";
import {createPartRecordStoreV1} from "../../🌐️part-records/🟨️.mjs";
import {createEnvPinStoreV1} from "../../📌️env-pins/🟨️.mjs";
import {runWholeReadV1} from "../../🔁️verifier-loop/🫧️overlay-read/🟨️.mjs";
import {READ_BUDGET_MESSAGES_V1,READ_BUDGET_POLICY_V1,createReadBudgetV1,createReadCheckpointV1,decideReadBudgetV1,importProbeV1,preflightImportsV1,preflightModulesV1,renderReadBudgetMessageV1,runBoundedReadV1,serveSmallPlanV1} from "../🟨️.mjs";

const here=dirname(fileURLToPath(import.meta.url)),python=Bun.which("python3")??Bun.which("python"),graphOracle=join(here,"../../../🧪️tests/🐍️.py");
const scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"bounded-read-")),clean=(dir:string)=>rmSync(dir,{recursive:true,force:true});
const NAMES=["p0","p1","p2","p3","p4","p5"],IMPLEMENTATION="a".repeat(64),P=READ_BUDGET_POLICY_V1;
const rig=(dir:string,extra:Record<string,unknown>={})=>{
 const made=createMockHost(dir),host:any={...made.host,withOverlay:(body:any)=>body({root:join(dir,".gen")},{published:[]}),...extra};
 const reads:string[][]=[],pins=createEnvPinStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","owner-pins")}),read=async(names:readonly string[],signal?:AbortSignal)=>{reads.push([...names]);const newest=await pins.newest({signal});return(await loadGenerationGraphV1({...host,signal},{rowsOnly:true,closure:names,policy:"fresh",...newest?.head?{seed:newest.head}:{}})).result;};
 const records=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","verifier-records")});
 const parts=createPartRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","owner-parts")});
 return{host,made,read,reads,records,pins,parts,seal:()=>loadGenerationGraphV1(host,{policy:"fresh"})};
};
const generationOf=(dir:string)=>readGenerationPointerV1(readFileSync(join(dir,".gen",GENERATION_POLICY_V1.pointer))).generation;
const flatFiles=()=>Object.fromEntries(NAMES.flatMap(name=>[[`pkg/${name}/project.json`,JSON.stringify({name,package:`@syn/${name}`,uses:[]})],[`pkg/${name}/src/index.ts`,"export const v=0;\n"]]));
const editAll=async(dir:string)=>{await new Promise(resolve=>setTimeout(resolve,20));await applyOps(dir,NAMES.map(name=>({op:"write" as const,path:`pkg/${name}/src/index.ts`,content:`export const v=${name.length}${name};\n`})));};
const chainFiles=()=>{
 const files:Record<string,string>={};
 for(const[name,imports]of[["a",["@syn/b"]],["b",["@syn/c"]],["c",[]],["d",["@syn/e"]],["e",[]]] as [string,string[]][])files[`pkg/${name}/project.json`]=JSON.stringify({name,package:`@syn/${name}`,uses:[]}),files[`pkg/${name}/src/index.ts`]=imports.map(spec=>`import "${spec}";`).join("\n")+"\nexport const v=1;\n";
 return files;
};
const pythonGraph=(dir:string,names:string[])=>{const graph=JSON.parse(Bun.spawnSync([python!,"-I",graphOracle,"graph",dir]).stdout.toString());return{...graph,projects:Object.fromEntries(Object.entries(graph.projects).filter(([name])=>names.includes(name))),dependencies:graph.dependencies.filter((edge:any)=>names.includes(edge.source)&&names.includes(edge.target))};};
const shape=(graph:any,names:string[])=>JSON.parse(canonicalJsonV1({projects:Object.fromEntries(Object.entries(graph.projects).filter(([name])=>names.includes(name))),dependencies:graph.dependencies.filter((edge:any)=>names.includes(edge.source)&&names.includes(edge.target))}));
const clock=(start=0)=>{let at=start;return{now:()=>at,advance:(seconds:number)=>{at+=seconds*1000;}};};
const manual=()=>{const runs:(()=>unknown)[]=[];return{runs,schedule:(run:()=>unknown)=>{runs.push(run);return()=>undefined;},tick:()=>runs.forEach(run=>run())};};
const memory=()=>{const lines:string[]=[];return{lines,say:(key:string,fields:Record<string,string|number>)=>lines.push(key+":"+Object.values(fields).join(","))};};

test("the budget verdict equals the independent Python oracle and the fixture on every case: time, then memory, then segment",async()=>{
 const fixture=join(here,"🔣️.json"),document=JSON.parse(readFileSync(fixture,"utf8")),oracle=Bun.spawn([python!,"-I",join(here,"🐍️oracle/🐍️.py"),fixture],{stdout:"pipe"});
 const answered=JSON.parse(await new Response(oracle.stdout).text());expect(await oracle.exited).toBe(0);
 expect(document.policy).toEqual({maximumMegabytes:P.maximumMegabytes,maximumSeconds:P.maximumSeconds,segmentSeconds:P.segmentSeconds});
 const mine=document.cases.map((row:any)=>decideReadBudgetV1({elapsedSeconds:row.elapsedSeconds,segmentSeconds:row.segmentSeconds,residentMegabytes:row.residentMegabytes})??null);
 expect(mine).toEqual(answered);expect(mine).toEqual(document.cases.map((row:any)=>row.verdict));
});

test("the meter samples the clock and the memory, aborts its signal with the first verdict and keeps it",()=>{
 const time=clock(1000),sampler=manual();let resident=100;
 const meter=createReadBudgetV1({now:time.now,resident:()=>resident,schedule:sampler.schedule});
 expect(sampler.runs.length).toBe(1);sampler.tick();expect(meter.verdict()).toBeUndefined();expect(meter.signal.aborted).toBe(false);
 resident=P.maximumMegabytes+1;sampler.tick();
 expect(meter.verdict()).toBe("memory");expect(meter.signal.aborted).toBe(true);expect(String(meter.signal.reason.message)).toContain("memory");
 time.advance(P.maximumSeconds);sampler.tick();expect(meter.verdict()).toBe("memory");
 const late=createReadBudgetV1({now:time.now,startedAt:0,resident:()=>1,schedule:sampler.schedule});expect(late.check()).toBe("time");
});

test("the checkpoint round trips, is replaced whole, and a damaged or foreign file reads as absent",async()=>{
 const dir=scratch();
 try{
  const fs=createNodeFilePortV1(),root=join(dir,"records"),store=createReadCheckpointV1({fs,root,now:()=>42});
  expect(await store.load()).toBeUndefined();
  const saved=await store.save({segment:1,reason:"segment",done:3,total:9,implementation:IMPLEMENTATION});
  expect(await store.load()).toEqual(saved);expect(saved.at).toBe(42);
  await store.save({segment:2,reason:"memory",done:5,total:9,implementation:IMPLEMENTATION,environment:"e".repeat(64)});
  expect((await store.load())!.segment).toBe(2);expect((await store.load())!.environment).toBe("e".repeat(64));
  writeFileSync(join(root,P.checkpoint),'{"version":1,"segment":1}');expect(await store.load()).toBeUndefined();
  writeFileSync(join(root,P.checkpoint),"not json");expect(await store.load()).toBeUndefined();
  await store.save({segment:1,reason:"time",done:0,total:0,implementation:IMPLEMENTATION});await store.clear();expect(existsSync(join(root,P.checkpoint))).toBe(false);
 }finally{clean(dir);}
});

test("messages exist in English and German with the same fields, and a reason is worded in the language asked",()=>{
 const fields=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort().join();
 expect(Object.keys(READ_BUDGET_MESSAGES_V1.en).sort()).toEqual(Object.keys(READ_BUDGET_MESSAGES_V1.de).sort());
 for(const key of Object.keys(READ_BUDGET_MESSAGES_V1.en))expect(fields(READ_BUDGET_MESSAGES_V1.de[key]!)).toBe(fields(READ_BUDGET_MESSAGES_V1.en[key]!));
 const paused={reason:"memory",done:3,total:9,segment:1};
 expect(renderReadBudgetMessageV1("paused",paused,"en")).toContain("memory above the budget");expect(renderReadBudgetMessageV1("paused",paused,"de")).toContain("Speicher über dem Rahmen");
 expect(()=>renderReadBudgetMessageV1("paused",paused,"fr" as never)).toThrow();
});

test("a segment out of time pauses between owners, the next segment derives only the owners that do not hold, each owner once, and the checkpoint is gone at the end",async()=>{
 const dir=scratch();
 try{
  await seed(dir,flatFiles());
  const world=rig(dir);await world.seal();await editAll(dir);world.made.log.length=0;
  const time=clock(),sampler=manual(),told=memory(),checkpoint=createReadCheckpointV1({fs:createNodeFilePortV1(),root:join(dir,".gen","verifier-records")});
  let released=0,derivedBefore=0,runs=0;
  const run=({signal}:{signal:AbortSignal})=>{
   runs++;
   const read=async(names:readonly string[],at?:AbortSignal)=>{
    const result=await world.read(names,at);
    if(runs===1&&names.length>0&&names.length<NAMES.length&&world.reads.filter(row=>row.length>0&&row.length<NAMES.length).length===2){time.advance(P.segmentSeconds);sampler.tick();}
    return result;
   };
   return runWholeReadV1({read,records:world.records,pins:world.pins,parts:world.parts,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",signal,batch:2,observeSlice:2,observeFirst:true});
  };
  const out=await runBoundedReadV1({run,release:async()=>{released++;derivedBefore=(await world.records.heads(NAMES)).heads.size;},resident:()=>500,checkpoint,now:time.now,schedule:sampler.schedule,say:told.say,implementation:IMPLEMENTATION});
  expect(out.reason).toBe("complete");expect(out.confirmed).toBe(true);expect(out.segments).toBe(2);expect(out.paused).toEqual(["segment"]);expect(released).toBe(1);
  expect(derivedBefore).toBe(4);expect(world.made.log.flatMap(row=>row.full).sort()).toEqual(NAMES);
  expect(told.lines[0]).toMatch(/^paused:segment,/u);expect(told.lines[1]).toBe("resumed:2,500");
  const{heads}=await world.records.heads(NAMES);expect(heads.size).toBe(6);for(const name of NAMES)expect(heads.get(name)!.length).toBe(1);for(const name of NAMES)expect(heads.get(name)![0]!.seq).toBe(0);
  expect(await checkpoint.load()).toBeUndefined();
 }finally{clean(dir);}
});

test("memory that stays above the budget after the release stops the read with the progress kept; a new run (a new process) derives only the rest, once",async()=>{
 const dir=scratch();
 try{
  await seed(dir,flatFiles());
  const world=rig(dir);await world.seal();await editAll(dir);world.made.log.length=0;
  const sampler=manual(),told=memory(),checkpoint=createReadCheckpointV1({fs:createNodeFilePortV1(),root:join(dir,".gen","verifier-records")});
  let heavy=false;
  const run=(slice:number)=>({signal}:{signal:AbortSignal})=>{
   const read=async(names:readonly string[],at?:AbortSignal)=>{const result=await world.read(names,at);if(names.length>0&&world.reads.filter(row=>row.length>0).length===2){heavy=true;sampler.tick();}return result;};
   return runWholeReadV1({read,records:world.records,pins:world.pins,parts:world.parts,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",signal,batch:1,observeSlice:slice});
  };
  const first=await runBoundedReadV1({run:run(2),resident:()=>heavy?P.maximumMegabytes+500:300,checkpoint,schedule:sampler.schedule,say:told.say,implementation:IMPLEMENTATION});
  expect(first.reason).toBe("budget");expect(first.stopped).toBe("memory");expect(first.confirmed).toBe(false);expect(first.segments).toBe(1);
  expect(told.lines.some(line=>line.startsWith("overBudget:memory,"))).toBe(true);
  const saved=(await checkpoint.load())!;expect(saved.reason).toBe("memory");expect(saved.total).toBeGreaterThan(0);expect(saved.implementation).toBe(IMPLEMENTATION);
  const kept=(await world.records.heads(NAMES)).heads.size,derivedFirst=world.made.log.flatMap(row=>row.full);expect(kept).toBe(4);expect(derivedFirst.length).toBe(4);world.reads.length=0;world.made.log.length=0;heavy=false;
  const second=await runBoundedReadV1({run:()=>runWholeReadV1({read:world.read,records:world.records,pins:world.pins,parts:world.parts,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",batch:1}),resident:()=>300,checkpoint,schedule:sampler.schedule,implementation:IMPLEMENTATION});
  expect(second.reason).toBe("complete");expect(second.confirmed).toBe(true);
  const{heads}=await world.records.heads(NAMES);expect(heads.size).toBe(6);for(const name of NAMES)expect(heads.get(name)![0]!.seq).toBe(0);
  expect([...derivedFirst,...world.made.log.flatMap(row=>row.full)].sort()).toEqual(NAMES);
  expect(await checkpoint.load()).toBeUndefined();
 }finally{clean(dir);}
});

test("the whole time budget ends the read at once, a caller's own cancellation is the caller's, and a run that fails to pin is passed on",async()=>{
 const time=clock(),sampler=manual(),told=memory(),stored:unknown[]=[];
 const checkpoint={save:async(row:unknown)=>{stored.push(row);return row as never;},load:async()=>undefined,clear:async()=>undefined};
 const cut=await runBoundedReadV1({run:async({signal})=>{time.advance(P.maximumSeconds);sampler.tick();return{reason:signal.aborted?"cancelled":"complete",usable:4,total:9,confirmed:false};},resident:()=>1,checkpoint,now:time.now,schedule:sampler.schedule,say:told.say,implementation:IMPLEMENTATION});
 expect(cut.reason).toBe("budget");expect(cut.stopped).toBe("time");expect(stored.length).toBe(1);expect((stored[0] as any).done).toBe(4);expect(told.lines.at(-1)).toMatch(/^overBudget:time,4,9,/u);
 const own=new AbortController(),mine=await runBoundedReadV1({run:async()=>{own.abort();return{reason:"cancelled",usable:1,total:2};},resident:()=>1,signal:own.signal,schedule:sampler.schedule,implementation:IMPLEMENTATION});
 expect(mine.reason).toBe("cancelled");expect(mine.stopped).toBeUndefined();
 const none=await runBoundedReadV1({run:async()=>({reason:"no-pin",usable:0,total:0}),resident:()=>1,schedule:sampler.schedule,implementation:IMPLEMENTATION});expect(none.reason).toBe("no-pin");
 let segments=0;const limit={...P,maximumSegments:2},again=await runBoundedReadV1({run:async({signal})=>{segments++;time.advance(P.segmentSeconds);sampler.tick();return{reason:signal.aborted?"cancelled":"complete",usable:1,total:2};},resident:()=>1,policy:limit,now:time.now,schedule:sampler.schedule,implementation:IMPLEMENTATION});
 expect(again.reason).toBe("budget");expect(segments).toBe(2);
});

test("observing in slices publishes the same records as one read of everything, slice by slice, and a cancellation keeps the finished slices",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const world=rig(dir);await world.seal();
  await new Promise(resolve=>setTimeout(resolve,20));await writeFile(join(dir,"pkg/p4/src/index.ts"),'import "@syn/p0";\nexport const edited=1;\n');
  const whole=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","whole-records")}),sliced=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","sliced-records")}),rows:string[]=[];
  const one=await runWholeReadV1({pins:world.pins,parts:world.parts,read:world.read,records:whole,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test"});
  world.reads.length=0;
  const many=await runWholeReadV1({pins:world.pins,parts:world.parts,read:world.read,records:sliced,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",observeSlice:2,progress:row=>{rows.push(row.done+"/"+row.total);}});
  expect(one.confirmed).toBe(true);expect(many.confirmed).toBe(true);expect(many.observed).toBe(6);
  expect(world.reads.filter(names=>names.length===2).length).toBeGreaterThanOrEqual(3);expect(world.reads.filter(names=>names.length===NAMES.length).length).toBe(0);expect(rows.slice(0,3)).toEqual(["2/6","4/6","6/6"]);
  const left=(await whole.heads(NAMES)).heads,right=(await sliced.heads(NAMES)).heads;
  for(const name of NAMES)expect(right.get(name)![0]!.id).toBe(left.get(name)![0]!.id);
  const stop=new AbortController();let pairs=0;const cut=async(names:readonly string[],signal?:AbortSignal)=>{const result=await world.read(names,signal);if(names.length===2&&++pairs===2)stop.abort();return result;};
  const third=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","cut-records")}),told=memory();
  const cancelled=await runWholeReadV1({pins:world.pins,parts:world.parts,read:cut,records:third,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",observeSlice:2,signal:stop.signal,say:told.say});
  expect(cancelled.reason).toBe("cancelled");expect(cancelled.observed).toBe(4);expect(cancelled.confirmed).toBe(false);
 }finally{clean(dir);}
});

test("the preflight passes a loadable set, refuses a broken import with the module and the first error line in both languages, refuses a probe that hangs, and rethrows a cancellation",async()=>{
 const urls=["file:///a.mjs","file:///b.mjs"];
 expect((await preflightImportsV1({urls,probe:async()=>({ok:true}),language:"en"})).checked).toBe(2);
 expect((await preflightImportsV1({urls:[],probe:async()=>{throw new Error("never called");},language:"en"})).checked).toBe(0);
 const broken=async()=>({ok:false as const,module:"file:///b.mjs",detail:"Cannot find module './gone.mjs'"});
 const en=await preflightImportsV1({urls,probe:broken,language:"en"}).catch(error=>error),de=await preflightImportsV1({urls,probe:broken,language:"de"}).catch(error=>error);
 expect(en.code).toBe("GRAPH_READ_PREFLIGHT");expect(en.message).toContain("cannot load file:///b.mjs");expect(en.message).toContain("gone.mjs");expect(de.message).toContain("kann file:///b.mjs nicht laden");
 const hang=(_urls:readonly string[],{signal}:{signal?:AbortSignal}={})=>new Promise<never>((_,reject)=>signal?.addEventListener("abort",()=>reject(signal.reason)));
 const slow=await preflightImportsV1({urls,probe:hang,seconds:0.02,language:"en"}).catch(error=>error);expect(slow.code).toBe("GRAPH_READ_PREFLIGHT_TIMEOUT");
 const own=new AbortController(),waiting=preflightImportsV1({urls,probe:hang,seconds:60,signal:own.signal,language:"en"}).catch(error=>error);own.abort(new Error("stop"));expect((await waiting).message).toBe("stop");
});

test("the production probe loads real modules in a child process, names the module and the line of a broken import, and ends the child with the signal",async()=>{
 const dir=scratch();
 try{
  mkdirSync(dir,{recursive:true});
  writeFileSync(join(dir,"good.mjs"),"export const ok=1;\n");writeFileSync(join(dir,"bad.mjs"),'import "./missing.mjs";\nexport const ok=1;\n');writeFileSync(join(dir,"throws.mjs"),'throw new Error("boom at load");\n');
  const url=(name:string)=>pathToFileURL(join(dir,name)).href,probe=importProbeV1();
  expect(await probe([url("good.mjs")])).toEqual({ok:true});
  const missing:any=await probe([url("good.mjs"),url("bad.mjs")]);expect(missing.ok).toBe(false);expect(missing.module).toBe(url("bad.mjs"));expect(missing.detail.length).toBeGreaterThan(0);
  const thrown:any=await probe([url("throws.mjs")]);expect(thrown.ok).toBe(false);expect(thrown.detail).toContain("boom at load");
  const stop=new AbortController();writeFileSync(join(dir,"wait.mjs"),"await new Promise(resolve=>setTimeout(resolve,60000));\n");
  const waiting=probe([url("wait.mjs")],{signal:stop.signal}).catch(error=>error);setTimeout(()=>stop.abort(new Error("cancelled probe")),300);
  expect((await waiting).message).toBe("cancelled probe");
 }finally{clean(dir);}
},60000);

test("the farm preflight modules of this installation exist and load in a child process within the declared seconds",async()=>{
 const urls=preflightModulesV1();
 expect(urls.length).toBe(P.preflight.modules.length);for(const url of urls)expect(existsSync(fileURLToPath(url))).toBe(true);
 const started=Date.now(),out=await preflightImportsV1({urls,language:"en"});
 expect(out.checked).toBe(urls.length);expect(Date.now()-started).toBeLessThan(P.preflight.seconds*1000);
 expect(preflightModulesV1(join(tmpdir(),"no-such-build-folder/"))).toEqual([]);
},180000);

test("a small plan is answered from the records: finished owners are kept, only the edited owner of its closure is derived, a larger plan is declined and nothing outside the closure is touched",async()=>{
 const dir=scratch();
 try{
  await seed(dir,chainFiles());
  const world=rig(dir);await world.seal();
  const warm=await runWholeReadV1({pins:world.pins,parts:world.parts,read:world.read,records:world.records,names:()=>["a","b","c","d","e"],implementation:IMPLEMENTATION,by:"test"});expect(warm.confirmed).toBe(true);
  const before=(await world.records.heads(["a","b","c","d","e"])).heads;
  await applyOps(dir,[{op:"write",path:"pkg/c/src/index.ts",content:"export const v=3;\n"},{op:"write",path:"pkg/e/src/index.ts",content:"export const v=5;\n"}]);
  world.made.log.length=0;
  const out=await serveSmallPlanV1({read:world.read,records:world.records,pins:world.pins,parts:world.parts,roots:["a"],implementation:IMPLEMENTATION,by:"test"});
  expect(out.confirmed).toBe(true);expect(out.closure).toEqual(["a","b","c"]);expect(out.published).toBe(1);
  const after=(await world.records.heads(["a","b","c","d","e"])).heads,newest=(await world.pins.pin())!;
  for(const name of["a","b"])expect(after.get(name)![0]!.id).toBe(before.get(name)![0]!.id);
  expect(after.get("c")![0]!.id).not.toBe(before.get("c")![0]!.id);expect(after.get("c")![0]!.seq).toBe(before.get("c")![0]!.seq+1);
  for(const name of["d","e"])expect(after.get(name)![0]!.id).toBe(before.get(name)![0]!.id);
  for(const name of["a","b","c"])expect(ownerRecordHoldsV1(after.get(name)![0]!,newest.index,IMPLEMENTATION,newest.facts)).toBe(true);
  expect(ownerRecordHoldsV1(after.get("e")![0]!,newest.index,IMPLEMENTATION,newest.facts)).toBe(true);
  expect(world.made.log.flatMap(row=>row.full)).toEqual(["c"]);
  const repeat=await serveSmallPlanV1({read:world.read,records:world.records,pins:world.pins,parts:world.parts,roots:["a"],implementation:IMPLEMENTATION,by:"test"});
  expect(repeat.confirmed).toBe(true);expect(repeat.published).toBe(0);expect(world.made.log.flatMap(row=>row.full)).toEqual(["c"]);
  const reads=world.reads.length,wide=await serveSmallPlanV1({read:world.read,records:world.records,pins:world.pins,parts:world.parts,roots:["a","d"],implementation:IMPLEMENTATION,by:"test",limits:{maximumRoots:1,maximumOwners:9}});
  expect(wide.reason).toBe("large");expect(wide.confirmed).toBe(false);expect(world.reads.length).toBe(reads);
  const tight=await serveSmallPlanV1({read:world.read,records:world.records,pins:world.pins,parts:world.parts,roots:["a"],implementation:IMPLEMENTATION,by:"test",limits:{maximumRoots:4,maximumOwners:2}});
  expect(tight.reason).toBe("large");expect(tight.closure).toEqual([]);
  expect(renderOwnerRecordMessageV1("cancelled",{done:1,total:2},"en").length).toBeGreaterThan(0);
 }finally{clean(dir);}
});

test("production: beside a whole read a small fresh plan is answered from the owner records without custody or publication, equals the independent graph, and derives only what moved",async()=>{
 const dir=scratch();
 try{
  await seed(dir,chainFiles());
  const first=createMockHost(dir);await loadGenerationGraphV1(first.host);expect(generationOf(dir)).toBe(0);
  await new Promise(resolve=>setTimeout(resolve,20));
  await applyOps(dir,[{op:"write",path:"pkg/c/src/index.ts",content:"export const v=3;\n"},{op:"write",path:"pkg/e/src/index.ts",content:"export const v=5;\n"}]);
  const world=rig(dir,{wholeBusy:async()=>true}),lines:string[]=[],spy=process.stderr.write.bind(process.stderr);
  process.stderr.write=((chunk:any)=>{lines.push(String(chunk));return true;}) as never;
  let answer:any;try{answer=await loadGenerationGraphV1(world.host,{policy:"fresh",closure:["a"]});}finally{process.stderr.write=spy as never;}
  expect(answer.stats.served).toBe("records");
  expect(world.made.events.filter(event=>event.startsWith("builder"))).toEqual([]);expect(generationOf(dir)).toBe(0);
  expect(world.made.log.flatMap(row=>row.full)).toEqual(["c"]);
  expect(shape(answer.graph,["a","b","c"])).toEqual(shape(pythonGraph(dir,["a","b","c"]),["a","b","c"]));
  expect(Object.keys(answer.graph.projects).sort()).toEqual(["a","b","c"]);
  expect(lines.join("")).toContain("answered from owner records");
  const again=await loadGenerationGraphV1(world.host,{policy:"fresh",closure:["a"]});expect(again.stats.served).toBe("records");expect(world.made.log.flatMap(row=>row.full)).toEqual(["c"]);
 }finally{clean(dir);}
},120000);

test("production: a whole fresh read that runs out of memory stops with GRAPH_READ_BUDGET instead of a custody build, keeps its progress, and the next run continues and completes",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const made=rig(dir);await made.seal();const events=made.made.events.length;
  await new Promise(resolve=>setTimeout(resolve,20));await writeFile(join(dir,"pkg/p4/src/index.ts"),'import "@syn/p0";\nexport const edited=1;\n');
  const sampler=manual();let heavy=false,calls=0;
  const budget={policy:{...P,observeSlice:2},resident:()=>heavy?P.maximumMegabytes+100:300,schedule:sampler.schedule};
  const first:any={...made.host,readBudget:budget,withOverlay:(body:any)=>{calls++;if(calls===2){heavy=true;sampler.tick();}return made.host.withOverlay(body);}};
  const lines:string[]=[],spy=process.stderr.write.bind(process.stderr);process.stderr.write=((chunk:any)=>{lines.push(String(chunk));return true;}) as never;
  let error:any;try{await loadGenerationGraphV1(first,{policy:"fresh"});}catch(caught){error=caught;}finally{process.stderr.write=spy as never;}
  expect(error?.code).toBe("GRAPH_READ_BUDGET");expect(error.stopped).toBe("memory");expect(error.message).toContain("run it again");
  expect(made.made.events.slice(events)).not.toContain("builder:held");expect(generationOf(dir)).toBe(0);
  const checkpoint=createReadCheckpointV1({fs:createNodeFilePortV1(),root:join(dir,".gen","owner-records")}),saved=await checkpoint.load();
  expect(saved?.reason).toBe("memory");expect(saved!.done).toBeGreaterThan(0);
  heavy=false;made.made.log.length=0;lines.length=0;process.stderr.write=((chunk:any)=>{lines.push(String(chunk));return true;}) as never;
  let answer:any;try{answer=await loadGenerationGraphV1({...made.host,readBudget:{policy:P,resident:()=>300,schedule:sampler.schedule}},{policy:"fresh"});}finally{process.stderr.write=spy as never;}
  expect(answer.stats.served).toBe("records");expect(Object.keys(answer.graph.projects).sort()).toEqual(NAMES);
  expect(made.made.log.flatMap(row=>row.full).length).toBeLessThanOrEqual(1);expect(lines.join("")).toContain("whole read resumes");
  expect(await checkpoint.load()).toBeUndefined();
 }finally{clean(dir);}
},120000);
