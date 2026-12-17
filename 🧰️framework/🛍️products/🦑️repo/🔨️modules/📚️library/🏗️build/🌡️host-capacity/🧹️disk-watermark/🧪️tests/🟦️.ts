import {TEST_WARDEN_INPUT_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🎛️policy/🟦️.ts";
/** 🪣️ Contract: the host warden reclaims disk space itself. Below the soft watermark of the volume it starts one `repo cache gc` of the cache areas, below the hard watermark it collects the whole machine and replaces a running soft reclaim, never two at once; heavy admissions (cargo, wasm builds) wait for the reclaim below the hard watermark instead of failing with no space left; `repo capacity status` reports it. The free-space timelines are language-agnostic scenarios replayed by an independent Python implementation and by the real controller under a fake clock; both must produce the authored trace.
 * @see ../🔣️.json
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {hostWardenCodeDigestV1,runHostWardenLoopV1,type HostWardenPortsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {HOST_WARDEN_SOURCES_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {waitForHeavyCommandDiskV1} from "../../💽️disk/🟦️.ts";
import {cacheArgumentsV1} from "../../../🧹️cache-gc/⌨️command/🟦️.ts";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {resolveMachineTotalV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";
import {createDiskWatermarkV1,type DiskWatermarkRunRequestV1} from "../🎛️controller/🟦️.ts";
import {createDiskWatermarkOverrideReaderV1,createUnmanagedDirectoryCensusV1,measureDiskWatermarkFactsV1,runDiskWatermarkReclaimV1,takeDiskWatermarkLeaseV1} from "../🔌️real/🟦️.ts";
import inodeCases from "./🧫️fixtures/📇️inodes.json";
import {DISK_WATERMARK_POLICY_V1,awaitDiskWatermarkV1,decideDiskWatermarkV1,diskFactsInodeMarksV1,diskInodeLevelV1,diskInodeMarksV1,diskWatermarkReclaimV1,diskWatermarkLevelV1,diskWatermarkRuleBytesV1,diskWatermarkStatePathV1,formatDiskWatermarkStatusV1,heavyDiskAdmissionV1,isDiskWatermarkStateV1,readDiskWatermarkOverrideV1,readDiskWatermarkPolicyV1,readDiskWatermarkStateV1,resolveDiskWatermarksV1,type DiskWatermarkOverrideV1,type DiskWatermarkStateV1} from "../🟦️.ts";
import policyDocument from "../🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import corpus from "./🧫️fixtures/🔣️.json";
import corpusSchema from "./🧬️schema/🔣️.json";

const GIB=1024**3,python=requirePinnedTestToolV1("python"),oracle=join(import.meta.dir,"./🐍️oracle/🐍️.py"),roots:string[]=[];
const fresh=()=>{const root=mkdtempSync(join(tmpdir(),"wm-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
type ScenarioV1=(typeof corpus.scenarios)[number];
type EventV1=Record<string,unknown>;
const ajv=()=>new Ajv({strict:false}),ENFORCING={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
const idle=()=>new Promise<void>(done=>{setImmediate(done);});

/** 🌍️ Replays one scenario through the real controller and the real admission wait: one step of one second, a fake clock, a fake volume, a fake reclaim that frees its bytes when its duration is over and ends at once when cancelled. */
async function replay(scenario:ScenarioV1):Promise<readonly EventV1[]>{
 const trace:EventV1[]=[],writes:string[]=[],sleepers:{at:number;wake:()=>void}[]=[],admissions:Promise<void>[]=[];
 type Spec={durationMilliseconds:number;freesBytes:number;exitCode:number};
 const row=scenario as {controller?:boolean;override?:DiskWatermarkOverrideV1;leaseBusy?:readonly number[]};
 let at=0,free=scenario.startFreeBytes,running:{spec:Spec;level:"soft"|"hard";ends:number;finish:(code:number)=>void}|undefined,published:DiskWatermarkStateV1|undefined,seen="";
 const specs=scenario.reclaim as unknown as Record<string,Spec>,override=row.override,busy=row.leaseBusy;
 const facts=()=>({partition:"/",totalBytes:scenario.totalBytes,freeBytes:free});
 const controller=createDiskWatermarkV1({role:()=>"coordinator",
  policy:ENFORCING,platform:scenario.platform,pid:1,facts,now:()=>at,
  override:()=>({...override===undefined?{}:{value:override},source:override===undefined?"default" as const:"machine-file" as const}),
  lease:()=>busy!==undefined&&at>=busy[0]!&&at<busy[1]!?undefined:()=>undefined,
  write:line=>{writes.push(line);},
  publish:state=>{published=state;},
  run:(request:DiskWatermarkRunRequestV1)=>new Promise((accept,reject)=>{
   const spec=specs[request.level]!;
   running={spec,level:request.level,ends:at+spec.durationMilliseconds,finish:code=>{
    free+=spec.freesBytes;
    running=undefined;accept({exitCode:code});}};
   trace.push({atMs:at,kind:"start",level:request.level,reclaimBytes:controller.state().gc.reclaimBytes,arguments:[...request.arguments]});
   request.signal.addEventListener("abort",()=>{running=undefined;reject(new DOMException("aborted","AbortError"));},{once:true});
  }),
 });
 const ended=()=>{const last=controller.state().last,key=last===undefined?"":`${last.startedMs}.${last.endedMs}.${last.outcome}`;if(last!==undefined&&key!==seen){seen=key;trace.push({atMs:at,kind:"end",level:last.level,outcome:last.outcome,freedBytes:last.freedBytes});}};
 const marksOf=(total:number)=>{try{return resolveDiskWatermarksV1({platform:scenario.platform,totalBytes:total,...override===undefined?{}:{override}});}catch{return resolveDiskWatermarksV1({platform:scenario.platform,totalBytes:total});}};

 const startAdmission=(entry:{id:string;needBytes:number})=>{
  const began=at;
  admissions.push(awaitDiskWatermarkV1({facts,marks:value=>marksOf(value.totalBytes),state:()=>published!==undefined&&at-published.atMs<=DISK_WATERMARK_POLICY_V1.state.staleMilliseconds?published:null,needBytes:entry.needBytes,now:()=>at,sleep:milliseconds=>new Promise<void>(done=>{sleepers.push({at:at+milliseconds,wake:done});})}).then(result=>{trace.push({atMs:at,kind:"admission",id:entry.id,startedMs:began,outcome:result.outcome,...result.reason===undefined?{}:{reason:result.reason}});}));
 };
 for(at=0;at<=scenario.endMilliseconds;at+=1000){
  for(const change of scenario.changes)if(change.atMs===at)free+=change.deltaBytes;
  if(running!==undefined&&running.ends<=at){running.finish(running.spec.exitCode);await idle();ended();}
  if(row.controller!==false){
   const mark=trace.length,before=controller.state().level,escalated=controller.state().counters.escalated,observed=writes.filter(line=>line.includes("observe mode")).length;
   controller.tick(scenario.mode as "enforce"|"observe");
   const state=controller.state(),lead:EventV1[]=[];
   if(state.level!==before)lead.push({atMs:at,kind:"level",level:state.level});
   trace.splice(mark,0,...lead);
   if(state.counters.escalated>escalated)trace.push({atMs:at,kind:"escalate"});
   if(writes.filter(line=>line.includes("observe mode")).length>observed)trace.push({atMs:at,kind:"observe",level:state.level});
   await idle();ended();
  }
  for(const sleeper of sleepers.filter(entry=>entry.at<=at)){sleepers.splice(sleepers.indexOf(sleeper),1);sleeper.wake();await idle();}
  for(const entry of scenario.admissions)if(entry.atMs===at){startAdmission(entry);await idle();}
 }
 await controller.stop();
 return trace;
}

test("the policy, the scenarios and the machine file keys are closed by their schemas",()=>{
 const override=(value:unknown)=>{const check=new Ajv({strict:false}).compile({$defs:schema.$defs,$ref:"#/$defs/Override"} as never);return check(value);};
 const validator=ajv();
 expect(validator.validate(schema,policyDocument),JSON.stringify(validator.errors)).toBe(true);
 expect(validator.validate(corpusSchema,corpus),JSON.stringify(validator.errors)).toBe(true);
 expect(validator.validate(corpusSchema,{...corpus,scenarios:[{...corpus.scenarios[0],mode:"sometimes"}]})).toBe(false);
 expect(validator.validate(corpusSchema,{...corpus,scenarios:[{...corpus.scenarios[0],endMilliseconds:1500}]})).toBe(false);
 expect(override({soft:{bytes:1},hard:{percent:5}})).toBe(true);
 expect(override({soft:{}})).toBe(false);
 expect(override({middle:{bytes:1}})).toBe(false);expect(override({images:{soft:{bytes:1}}})).toBe(false);
 expect(validator.validate(schema,{...policyDocument,platforms:{...policyDocument.platforms,darwin:{...policyDocument.platforms.darwin,extra:1}}})).toBe(false);
 const refusal=(value:unknown)=>{try{readDiskWatermarkPolicyV1(value);}catch(error){if(isRepoErrorV1(error))return error;throw error;}throw Error("expected policy refusal");};
 const order=refusal({...policyDocument,platforms:{...policyDocument.platforms,linux:{...policyDocument.platforms.linux,hard:{bytes:30*GIB,percent:5}}}});
 expect(order).toMatchObject({code:"invalid",key:"build.host-capacity.disk-watermark-order-invalid",values:{name:"linux"}});
 expect(renderRepoErrorV1(order,"de")).toBe("Platten-Wasserstand-Reihenfolge ungültig: linux");
 const invalid=refusal({...policyDocument,version:2});
 expect(invalid).toMatchObject({code:"invalid",key:"build.host-capacity.disk-watermark-policy-invalid"});
 expect(renderRepoErrorV1(invalid,"de")).toContain("Platten-Wasserstand-Richtlinie ungültig:");
});

test("every scenario is replayed by the independent Python implementation to the authored trace",()=>{
 const run=spawnSync(python,["-I",oracle],{input:JSON.stringify({policy:policyDocument,scenarios:corpus.scenarios}),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const traces=JSON.parse(run.stdout) as unknown[];
 expect(corpus.scenarios.length).toBeGreaterThan(20);
 for(const [index,scenario] of corpus.scenarios.entries())expect(traces[index],scenario.name).toEqual(scenario.expect.trace as never);
});

test("Law: the real controller and the real admission wait produce the authored trace of every scenario",async()=>{
 for(const scenario of corpus.scenarios)expect(await replay(scenario),scenario.name).toEqual(scenario.expect.trace as never);
});

test("Law: every reclaim the controller starts is a command line `repo cache gc` accepts, with ledger areas only",async()=>{
 const ledger=cacheLedgerV1(),seen=new Set<string>();
 for(const scenario of corpus.scenarios)for(const event of scenario.expect.trace as EventV1[])if(event.kind==="start"){
  const args=event.arguments as string[];
  expect(args[0]).toBe("cache");
  const parsed=cacheArgumentsV1(args.slice(1),ledger);
  expect(parsed.operation).toBe("gc");expect(parsed.reclaimBytes).toBe(event.reclaimBytes as number);expect(parsed.dryRun).toBe(false);
  seen.add(event.level as string+":"+(parsed.only===undefined?"all":[...parsed.only].join(",")));
 }
 expect([...seen].sort()).toEqual(["hard:all","soft:unit-cache,cargo-store,source-snapshots"]);
});

test("the watermarks are the smaller of the bytes and the percent of the volume, per platform, replaceable per machine and never inverted",()=>{
 const align=DISK_WATERMARK_POLICY_V1.alignBytes;
 expect(diskWatermarkRuleBytesV1({bytes:25*GIB,percent:12},undefined)).toBe(25*GIB);
 expect(diskWatermarkRuleBytesV1({bytes:25*GIB,percent:12},1000*GIB)).toBe(25*GIB);
 expect(diskWatermarkRuleBytesV1({bytes:25*GIB,percent:12},128*GIB)).toBe(Math.floor(128*GIB*12/(100*align))*align);
 expect(diskWatermarkRuleBytesV1({bytes:25*GIB,percent:12},1024)).toBe(align);
 const darwin=resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB}),linux=resolveDiskWatermarksV1({platform:"linux",totalBytes:931*GIB}),windows=resolveDiskWatermarksV1({platform:"win32",totalBytes:931*GIB});
 expect([darwin.softBytes,darwin.hardBytes,darwin.targetBytes]).toEqual([25*GIB,15*GIB,30*GIB]);
 expect([linux.softBytes,linux.hardBytes]).toEqual([20*GIB,10*GIB]);
 expect([windows.softBytes,windows.hardBytes]).toEqual([25*GIB,15*GIB]);
 expect(resolveDiskWatermarksV1({platform:"freebsd",totalBytes:931*GIB}).softBytes).toBe(20*GIB);
 const replaced=resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB,override:{soft:{bytes:60*GIB},hysteresis:{bytes:GIB}}});
 expect([replaced.softBytes,replaced.hardBytes,replaced.targetBytes]).toEqual([60*GIB,15*GIB,61*GIB]);
 expect(()=>resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB,override:{hard:{bytes:40*GIB}}})).toThrow(/harte Wasserstand|hard watermark/u);
 for(const platform of["darwin","linux","win32"]){const marks=resolveDiskWatermarksV1({platform,totalBytes:64*GIB});expect(marks.hardBytes).toBeLessThan(marks.softBytes);}
});

test("a level is left only above its watermark plus the hysteresis, so a reclaim that just reaches a mark does not flap",()=>{
 const marks=resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB});
 expect(diskWatermarkLevelV1(26*GIB,marks,"ok")).toBe("ok");
 expect(diskWatermarkLevelV1(24*GIB,marks,"ok")).toBe("soft");
 expect(diskWatermarkLevelV1(26*GIB,marks,"soft")).toBe("soft");
 expect(diskWatermarkLevelV1(30*GIB,marks,"soft")).toBe("ok");
 expect(diskWatermarkLevelV1(14*GIB,marks,"ok")).toBe("hard");
 expect(diskWatermarkLevelV1(16*GIB,marks,"hard")).toBe("hard");
 expect(diskWatermarkLevelV1(20*GIB,marks,"hard")).toBe("soft");
 expect(diskWatermarkLevelV1(40*GIB,marks,"hard")).toBe("ok");
});

test("a decision starts at most one reclaim: a hard reclaim is never replaced by a soft one and observe mode starts nothing",()=>{
 const marks=resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB});
 const decide=(freeBytes:number,memory:Parameters<typeof decideDiskWatermarkV1>[0]["memory"],mode:"observe"|"enforce"="enforce")=>decideDiskWatermarkV1({freeBytes,marks,memory,nowMs:100000,mode});
 const run=(level:"soft"|"hard",startedMs:number=99000,startFreeBytes:number=20*GIB,reclaimBytes:number=10*GIB)=>({level,startedMs,startFreeBytes,reclaimBytes});
 expect(decide(20*GIB,{level:"soft",running:run("hard")}).action).toBe("none");
 expect(decide(20*GIB,{level:"soft",running:run("soft")}).action).toBe("none");
 expect(decide(10*GIB,{level:"soft",running:run("hard")}).action).toBe("none");
 expect(decide(10*GIB,{level:"soft",running:run("soft")}).action,"a soft reclaim whose goal clears the hard watermark runs on").toBe("none");
 expect(decide(10*GIB,{level:"soft",running:run("soft",99000,5*GIB,4*GIB)}).action,"a soft reclaim that cannot reach the hard watermark is replaced").toBe("escalate");
 expect(decide(10*GIB,{level:"soft",running:run("soft",100000-DISK_WATERMARK_POLICY_V1.escalateStallMilliseconds)}).action,"a stalled soft reclaim is replaced").toBe("escalate");
 expect(decide(10*GIB,{level:"soft",running:run("soft"),last:{level:"hard",endedMs:99000,freedBytes:0,outcome:"futile"}}).action,"nothing is cancelled for a hard reclaim that would have to cool down").toBe("none");
 expect(decide(10*GIB,{level:"soft",running:run("soft")},"observe").action).toBe("none");
 expect(decide(10*GIB,{level:"ok"},"observe")).toEqual({level:"hard",driver:"bytes",action:"observe",start:"hard"});
 expect(decide(20*GIB,{level:"ok",last:{level:"soft",endedMs:99000,freedBytes:0,outcome:"futile"}}).action).toBe("cool");
 expect(decide(10*GIB,{level:"soft",last:{level:"soft",endedMs:99000,freedBytes:0,outcome:"futile"}}).action).toBe("start");
 expect(decide(10*GIB,{level:"hard",last:{level:"hard",endedMs:99000,freedBytes:0,outcome:"futile"}})).toEqual({level:"hard",driver:"bytes",action:"cool",untilMs:99000+DISK_WATERMARK_POLICY_V1.levels.hard.cooldownMilliseconds});
 expect(decide(20*GIB,{level:"ok",last:{level:"soft",endedMs:99000,freedBytes:0,outcome:"escalated"}}).action).toBe("start");
});

test("the controller never runs two reclaims at once, reports progress, ends on stop and reads what was freed from the volume",async()=>{
 let free=20*GIB,at=0,runs=0;const writes:string[]=[],states:DiskWatermarkStateV1[]=[];let abort:(()=>void)|undefined,progress:((line:string)=>void)|undefined;
 const controller=createDiskWatermarkV1({role:()=>"coordinator",policy:ENFORCING,platform:"darwin",pid:7,facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:free}),now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:line=>{writes.push(line);},publish:state=>{states.push(state);},run:request=>new Promise((accept,reject)=>{runs++;progress=request.progress;abort=()=>reject(new DOMException("aborted","AbortError"));request.signal.addEventListener("abort",abort!,{once:true});void accept;})});
 for(let step=0;step<5;step++){at+=1000;controller.tick("enforce");}
 expect(runs).toBe(1);
 expect(controller.busy()).toBe(true);
 progress!("unit-cache:units 12/40\u0007 collecting");
 await idle();
 const running=controller.state();
 expect(running.gc.state).toBe("running");
 expect(running.gc.progress).toBe("unit-cache:units 12/40  collecting");
 expect(running.gc.arguments).toEqual(["cache","gc",`--reclaim=${10*GIB}`,"--area=unit-cache,cargo-store,source-snapshots"]);
 expect(isDiskWatermarkStateV1(JSON.parse(JSON.stringify(running)))).toBe(true);
 free=26*GIB;
 await controller.stop();
 const state=controller.state();
 expect(state.last).toMatchObject({level:"soft",outcome:"cancelled",freedBytes:6*GIB});
 expect(state.counters.cancelled).toBe(1);
 expect(state.gc.state).toBe("cooling");
 expect(state.gc.nextMs).toBe(state.last!.endedMs+DISK_WATERMARK_POLICY_V1.levels.soft.settleMilliseconds);
 expect(writes.some(line=>line.includes("cancelled")&&line.includes("abgebrochen"))).toBe(true);
 expect(states.length).toBeGreaterThan(5);
});

test("an unreadable volume, a refused machine file and a missing lease leave the machine alone and say so once",()=>{
 const writes:string[]=[];let leaseFree=false,starts=0;
 const controller=createDiskWatermarkV1({role:()=>"coordinator",policy:ENFORCING,platform:"darwin",pid:1,facts:()=>undefined,now:()=>0,override:()=>({error:"bad",source:"default"}),lease:()=>leaseFree?()=>undefined:undefined,write:line=>{writes.push(line);},publish:()=>undefined,run:async()=>{starts++;return{exitCode:0};}});
 controller.tick("enforce");controller.tick("enforce");
 expect(starts).toBe(0);expect(controller.busy()).toBe(false);
 expect(writes.filter(line=>line.includes("diskWatermarks")).length).toBe(1);
 expect(controller.state().volume).toBeUndefined();
 leaseFree=false;
 const held=createDiskWatermarkV1({role:()=>"coordinator",policy:ENFORCING,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:5*GIB}),now:()=>0,override:()=>({source:"default"}),lease:()=>undefined,write:()=>undefined,publish:()=>undefined,run:async()=>{starts++;return{exitCode:0};}});
 held.tick("enforce");
 expect(starts).toBe(0);expect(held.state().level).toBe("hard");expect(held.state().gc.state).toBe("idle");
});

test("the host-wide lease names its holder, is refused to a second live process and taken over from a gone one",()=>{
 const path=join(fresh(),"nested","lease.json"),alive=new Set([4242]);
 const first=takeDiskWatermarkLeaseV1(path,{pid:4242,startMs:1},(pid)=>alive.has(pid));
 expect(first).toBeDefined();
 expect(JSON.parse(readFileSync(path,"utf8"))).toEqual({pid:4242,startMs:1});
 expect(takeDiskWatermarkLeaseV1(path,{pid:5151,startMs:2},(pid)=>alive.has(pid))).toBeUndefined();
 first!();
 const second=takeDiskWatermarkLeaseV1(path,{pid:5151,startMs:2},(pid)=>alive.has(pid));
 expect(second).toBeDefined();
 second!();
 writeFileSync(path,JSON.stringify({pid:4242,startMs:1}));alive.delete(4242);
 const taken=takeDiskWatermarkLeaseV1(path,{pid:5151,startMs:2},(pid)=>alive.has(pid));
 expect(taken).toBeDefined();
 expect(JSON.parse(readFileSync(path,"utf8")).pid).toBe(5151);
 taken!();
 expect(()=>readFileSync(path,"utf8")).toThrow();
});

test("the volume that is judged is the one with the least free space of the places the build system fills",()=>{
 const rows:Record<string,{partition:string;totalBytes:number;freeBytes:number}|undefined>={"/cas":{partition:"/a",totalBytes:100,freeBytes:60},"/work":{partition:"/b",totalBytes:100,freeBytes:20},"/gone":undefined};
 expect(measureDiskWatermarkFactsV1(["/cas","/work","/gone"],path=>rows[path])?.partition).toBe("/b");
 expect(measureDiskWatermarkFactsV1(["/gone"],path=>rows[path])).toBeUndefined();
});

test("the machine budget file replaces the watermarks without a total, is read again only when it changed and refuses what the schema refuses",()=>{
 expect(readDiskWatermarkOverrideV1(undefined)).toEqual({});
 expect(readDiskWatermarkOverrideV1("{")).toEqual({});
 expect(readDiskWatermarkOverrideV1(JSON.stringify({version:1,totalBytes:"50GiB"}))).toEqual({});
 expect(readDiskWatermarkOverrideV1(JSON.stringify({version:1,diskWatermarks:{soft:{bytes:1}}}))).toEqual({value:{soft:{bytes:1}}});
 expect(readDiskWatermarkOverrideV1(JSON.stringify({version:1,diskWatermarks:{soft:{percent:99}}})).error).toBeDefined();
 expect(readDiskWatermarkOverrideV1(JSON.stringify({version:1,diskWatermarks:{enabled:"no"}})).error).toBeDefined();
 expect(resolveMachineTotalV1({fileText:JSON.stringify({version:1,diskWatermarks:{enabled:false}})}).source).toBe("default");
 expect(resolveMachineTotalV1({fileText:JSON.stringify({version:1,totalBytes:"50GiB",diskWatermarks:{enabled:false}})}).source).toBe("file");
 expect(()=>resolveMachineTotalV1({fileText:JSON.stringify({version:1,diskWatermarks:"x"})})).toThrow();
 const workspace=fresh(),ledger=cacheLedgerV1();
 const read=createDiskWatermarkOverrideReaderV1({workspace,policy:{...DISK_WATERMARK_POLICY_V1,state:{...DISK_WATERMARK_POLICY_V1.state,overrideReadMilliseconds:0}}});
 expect(read()).toEqual({source:"default"});
 const directory=join(workspace,...ledger.roots.repository.directory.split("/")),file=join(directory,"🎚️machine-budget.json");
 mkdirSync(directory,{recursive:true});
 writeFileSync(file,JSON.stringify({version:1,diskWatermarks:{hard:{percent:3}}}));
 expect(read()).toEqual({source:"machine-file",value:{hard:{percent:3}}});
 writeFileSync(file,JSON.stringify({version:1,diskWatermarks:{hard:{percent:90}}}));
 expect(read().error).toBeDefined();
});

test("the state is published as a file, read back validated, ignored when stale and printed in both languages",()=>{
 const directory=fresh(),state:DiskWatermarkStateV1={version:1,atMs:1_000_000,pid:9,mode:"enforce",enabled:true,platform:"darwin",source:"default",level:"soft",volume:{partition:"/System/Volumes/Data",totalBytes:931*GIB,freeBytes:20*GIB},thresholds:{softBytes:25*GIB,hardBytes:15*GIB,targetBytes:30*GIB},gc:{state:"running",level:"soft",startedMs:970_000,startFreeBytes:20*GIB,reclaimBytes:10*GIB,arguments:["cache","gc"],progress:"unit-cache:units 12/40"},last:{level:"hard",startedMs:100_000,endedMs:200_000,outcome:"reclaimed",exitCode:0,freedBytes:30*GIB},counters:{started:3,escalated:1,cancelled:0,failed:0,futile:1}};
 expect(isDiskWatermarkStateV1(state)).toBe(true);
 expect(isDiskWatermarkStateV1({...state,level:"critical"})).toBe(false);
 expect(readDiskWatermarkStateV1(directory,1_000_100)).toBeNull();
 writeFileSync(diskWatermarkStatePathV1(directory),JSON.stringify(state));
 expect(readDiskWatermarkStateV1(directory,1_010_000)).toEqual(state);
 expect(readDiskWatermarkStateV1(directory,1_000_000+DISK_WATERMARK_POLICY_V1.state.staleMilliseconds+1)).toBeNull();
 writeFileSync(diskWatermarkStatePathV1(directory),"{");
 expect(readDiskWatermarkStateV1(directory,1_010_000)).toBeNull();
 const english=formatDiskWatermarkStatusV1("en",state,1_000_000),german=formatDiskWatermarkStatusV1("de",state,1_000_000);
 expect(english[0]).toContain("20 GiB free of 931 GiB on /System/Volumes/Data");
 expect(english[0]).toContain("soft 25 GiB, hard 15 GiB, target 30 GiB");
 expect(english.join("\n")).toContain("Disk reclaim soft running for 30s since 20 GiB free, goal 10 GiB: unit-cache:units 12/40");
 expect(english.join("\n")).toContain("Last disk reclaim: hard ended 800s ago, reclaimed, freed 30 GiB.");
 expect(english.at(-1)).toBe("Disk reclaims since the warden started: 3 started, 1 escalated, 0 cancelled, 0 failed, 1 futile.");
 expect(german[0]).toContain("20 GiB frei von 931 GiB");
 expect(german.join("\n")).toContain("Plattenrückgewinnung weich läuft seit 30s");
 expect(formatDiskWatermarkStatusV1("en",null)[0]).toContain("no warden state");
 expect(formatDiskWatermarkStatusV1("de",{...state,enabled:false})[0]).toContain("abgeschaltet");
 const cooling=formatDiskWatermarkStatusV1("en",{...state,gc:{state:"cooling",level:"hard",nextMs:1_060_000}},1_000_000);
 expect(cooling.join("\n")).toContain("Disk reclaim hard cools down for 60s more");
});

test("heavy admissions are cargo and the wasm builds, nothing else",()=>{
 expect(heavyDiskAdmissionV1("cargo")).toBe(true);
 expect(heavyDiskAdmissionV1("run",["sourcing:wasm-build"])).toBe(true);
 expect(heavyDiskAdmissionV1("run",["sourcing:build-wasm"])).toBe(true);
 expect(heavyDiskAdmissionV1("run",["plugin:wasm"])).toBe(true);
 expect(heavyDiskAdmissionV1("run",["sourcing:journey-cad"])).toBe(true);
 expect(heavyDiskAdmissionV1("run",["sourcing:test"])).toBe(false);
 expect(heavyDiskAdmissionV1("run",["sourcing:swasm"])).toBe(false);
 expect(heavyDiskAdmissionV1("command")).toBe(false);
});

test("a waiting admission reports its progress, ends on cancellation and is never started by a reclaim of its own",async()=>{
 let at=0,free=10*GIB;const lines:string[]=[],controller=new AbortController();
 const running:DiskWatermarkStateV1={version:1,atMs:0,pid:1,mode:"enforce",enabled:true,platform:"darwin",source:"default",level:"hard",gc:{state:"running",level:"hard",progress:"cargo-store:units 3/9"},counters:{started:1,escalated:0,cancelled:0,failed:0,futile:0}};
 const result=await awaitDiskWatermarkV1({facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:free}),marks:()=>resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB}),state:()=>({...running,atMs:at}),needBytes:4*GIB,now:()=>at,language:"en",report:line=>{lines.push(line);},signal:controller.signal,sleep:async milliseconds=>{at+=milliseconds;if(at>=12000)free=40*GIB;}});
 expect(result).toEqual({outcome:"waited"});
 expect(lines[0]).toContain("waiting for the disk reclaim (cargo-store:units 3/9)");
 expect(lines[0]).toContain("hard watermark 19 GiB");
 expect(lines.at(-1)).toContain("the disk reclaim made room: 40 GiB free on /");
 expect(lines.filter(line=>line.includes("waiting for")).length).toBe(3);
 free=10*GIB;at=0;controller.abort();
 await expect(awaitDiskWatermarkV1({facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:free}),marks:()=>resolveDiskWatermarksV1({platform:"darwin",totalBytes:931*GIB}),state:()=>({...running,atMs:at}),needBytes:0,now:()=>at,signal:controller.signal,sleep:async()=>undefined})).rejects.toThrow();
});

test("the reclaim runs as a child process: its lines are progress, the signal ends it, and a clean exit is answered",async()=>{
 const directory=fresh(),script=join(directory,"child.ts");
 writeFileSync(script,`console.log("args "+process.argv.slice(2).join(" "));console.log("workspace "+process.env.SEMIO_WORKSPACE_ROOT+" "+process.env.REPO_ROOT);console.error("scanning");if(process.argv.includes("--reclaim=1"))process.exit(3);if(process.argv.includes("--reclaim=2"))process.exit(0);if(process.platform!=="win32")process.on("SIGTERM",()=>setTimeout(()=>{console.log("closed safely");process.exit(0)},100));console.log("ready to stop");setInterval(()=>{},1000);`);
 let ready:(()=>void)|undefined;
 const lines:string[]=[],run=(arguments_:readonly string[],signal:AbortSignal=new AbortController().signal)=>runDiskWatermarkReclaimV1({workspace:directory,environment:process.env,command:[process.execPath,script]},{level:"hard",arguments:arguments_,signal,spawned:()=>undefined,progress:line=>{lines.push(line);if(line==="ready to stop")ready?.();}});
 expect(await run(["cache","gc","--reclaim=2"])).toEqual({exitCode:0});
 expect(lines).toContain("args cache gc --reclaim=2");
 expect(lines).toContain("workspace "+directory+" "+directory);
 expect(lines).toContain("scanning");
 expect(await run(["cache","gc","--reclaim=1"])).toEqual({exitCode:3});
 const controller=new AbortController(),waiting=new Promise<void>(resolve=>{ready=resolve;}),started=run(["cache","gc","--reclaim=9"],controller.signal);
 await waiting;controller.abort();
 await expect(started).rejects.toThrow();
 if(process.platform!=="win32")expect(lines).toContain("closed safely");
});

test("MOUNTED: the warden loop drives the controller every pass, stays alive while it is busy and stops its reclaim when it ends",async()=>{
 const directory=fresh(),written:string[]=[],policy:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,calmMilliseconds:1,tightMilliseconds:1,idleMilliseconds:5000};
 let now=1_000_000,busy=true,ticks=0,stops=0;const modes:string[]=[];
 const ports:HostWardenPortsV1={directory,now:()=>now,write:line=>written.push(line),mode:()=>"enforce",sample:async()=>({totalMegabytes:16384,availableMegabytes:9000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null}),table:async()=>[],signal:()=>undefined,sleep:async()=>{now+=1000;}};
 const watermark={tick:(mode:"observe"|"enforce")=>{ticks++;modes.push(mode);if(ticks===6)busy=false;},busy:()=>busy,stop:async()=>{stops++;}};
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy,code:"watermark",maxTicks:40,watermark});
 expect(result.reason).toBe("idle");
 expect(ticks).toBeGreaterThanOrEqual(10);
 expect(modes.every(mode=>mode==="enforce")).toBe(true);
 expect(stops).toBe(1);
 ticks=0;busy=false;now=1_000_000;stops=0;
 const idleResult=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:{...ports,directory:fresh()},policy,code:"watermark",maxTicks:40,watermark});
 expect(idleResult.reason).toBe("idle");
 expect(ticks).toBeLessThan(10);
 const throwing=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:{...ports,directory:fresh()},policy,code:"watermark",maxTicks:2,watermark:{...watermark,tick:()=>{throw Error("boom");}}});
 expect(throwing.reason).toBe("limit");
 expect(written.some(line=>line.includes("disk watermark failed")&&line.includes("Platten-Wasserstand"))).toBe(true);
 const observed:(Readonly<{memoryHold?:boolean;memoryDanger?:boolean}>|undefined)[]=[];
 const critical=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:{...ports,directory:fresh(),sample:async()=>({totalMegabytes:16384,availableMegabytes:1262,swapUsedMegabytes:3266,swapOutMegabytesPerSecond:327.85,compressedMegabytes:11129,pressure:"critical" as const,swapFreeMegabytes:473,swapVolumeFreeMegabytes:1980})},policy,code:"watermark",maxTicks:1,watermark:{...watermark,tick:(_mode,options)=>observed.push(options)}});
 expect(critical.reason).toBe("limit");
 expect(observed).toEqual([{memoryHold:true,memoryDanger:true}]);
});

test("the warden restarts on a change of the reclaim code: its sources are part of the digest of the warden",()=>{
 expect(hostWardenCodeDigestV1()).toMatch(/^[0-9a-f]{16}$/u);
 for(const path of["🧹️disk-watermark/🟦️.ts","🧹️disk-watermark/🔣️.json","🧹️disk-watermark/🧬️schema/🔣️.json","🧹️disk-watermark/🎛️controller/🟦️.ts","🧹️disk-watermark/🔌️real/🟦️.ts"])expect(HOST_WARDEN_SOURCES_V1.some(source=>source.endsWith(path)),path).toBe(true);
});

test("a volume so small that the percent rules collide keeps its watermarks ordered, an explicit inversion is still refused",()=>{
 for(const platform of["darwin","linux","win32"])for(const total of[GIB,2*GIB,4*GIB]){
  const marks=resolveDiskWatermarksV1({platform,totalBytes:total});
  expect(marks.hardBytes).toBeLessThan(marks.softBytes);
 }
 expect(()=>resolveDiskWatermarksV1({platform:"linux",totalBytes:96*GIB,override:{hard:{bytes:20*GIB,percent:50},soft:{bytes:10*GIB,percent:50}}})).toThrow();
});

test("the policy switches the automatic reclaim: in observe it reports what it would do and starts nothing, in enforce it starts the reclaim",()=>{
 expect(DISK_WATERMARK_POLICY_V1.reclaimMode).toBe("enforce");
 const writes:string[]=[];let starts=0;
 const make=(policy:typeof DISK_WATERMARK_POLICY_V1)=>createDiskWatermarkV1({role:()=>"coordinator",policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:5*GIB}),now:()=>0,override:()=>({source:"default"}),lease:()=>()=>undefined,write:line=>{writes.push(line);},publish:()=>undefined,run:async()=>{starts++;return{exitCode:0};}});
 const observing=make({...DISK_WATERMARK_POLICY_V1,reclaimMode:"observe"});observing.tick("enforce");observing.tick("enforce");
 expect(starts).toBe(0);expect(observing.state().mode).toBe("observe");expect(writes.filter(line=>line.includes("observe mode")).length).toBe(1);
 make(DISK_WATERMARK_POLICY_V1).tick("enforce");
 expect(starts).toBe(1);
});

test("a warden that is replaced by new code leaves its running reclaim alone and its child keeps the lease, while any other end cancels it",async()=>{
 let release:(()=>void)|undefined,aborted=false;const held:number[]=[];
 const controller=createDiskWatermarkV1({role:()=>"coordinator",policy:ENFORCING,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:5*GIB}),now:()=>0,override:()=>({source:"default"}),lease:()=>()=>undefined,holdLease:pid=>{held.push(pid);},write:()=>undefined,publish:()=>undefined,run:request=>new Promise(accept=>{request.spawned(4711);release=()=>accept({exitCode:0});request.signal.addEventListener("abort",()=>{aborted=true;accept({exitCode:null});});})});
 controller.tick("enforce");
 expect(held).toEqual([4711]);
 await controller.stop({detach:true});
 expect(aborted).toBe(false);expect(controller.state().gc.state).toBe("running");
 await controller.stop();
 expect(aborted).toBe(true);
 void release;
});

test("the lease stays held while the child of a warden that ended is alive and is taken over after it",()=>{
 const path=join(fresh(),"lease.json");
 writeFileSync(path,JSON.stringify({pid:4242,startMs:1,childPid:9191}));
 const alive=new Set([9191]);
 expect(takeDiskWatermarkLeaseV1(path,{pid:5151,startMs:2},()=>false,pid=>alive.has(pid))).toBeUndefined();
 alive.clear();
 const taken=takeDiskWatermarkLeaseV1(path,{pid:5151,startMs:2},()=>false,pid=>alive.has(pid));
 expect(taken).toBeDefined();taken!();
});

test("build directories outside every managed cache are counted in the background, biggest first, only below a watermark, and printed with the way out",async()=>{
 let at=0,sizes=0;const rows:Record<string,number>={"/home/t/src-wasm":21*GIB,"/home/t/src-hub":20*GIB,"/home/t/src-e2e":14*GIB,"/home/t/tiny":GIB/2};
 const census=createUnmanagedDirectoryCensusV1({home:"/home",now:()=>at,list:directory=>directory==="/home/t"?Object.keys(rows):[],size:async path=>{sizes++;return rows[path];}});
 expect(census(false)).toEqual([]);expect(sizes).toBe(0);
 expect(census(true)).toEqual([]);
 await idle();await idle();await idle();
 const found=census(false);
 expect(found).toEqual([{path:"/home/t/src-wasm",bytes:21*GIB},{path:"/home/t/src-hub",bytes:20*GIB},{path:"/home/t/src-e2e",bytes:14*GIB}]);
 census(true);await idle();expect(sizes,"measured once per refresh period").toBe(4);
 at=DISK_WATERMARK_POLICY_V1.unmanaged.refreshMilliseconds;census(true);await idle();await idle();await idle();expect(sizes).toBe(8);
 const state:DiskWatermarkStateV1={version:1,atMs:1,pid:1,mode:"observe",enabled:true,platform:"darwin",source:"default",level:"hard",gc:{state:"idle"},unmanaged:found,counters:{started:0,escalated:0,cancelled:0,failed:0,futile:0}};
 expect(isDiskWatermarkStateV1(state)).toBe(true);
 const line=formatDiskWatermarkStatusV1("en",state,1).find(row=>row.includes("outside the managed caches"))!;
 expect(line).toContain("55 GiB");expect(line).toContain("/home/t/src-wasm 21 GiB");expect(line).toContain("point native builds at a managed lane");
 expect(formatDiskWatermarkStatusV1("de",state,1).some(row=>row.includes("außerhalb der verwalteten Caches belegen 55 GiB"))).toBe(true);
});

test("a journey, a test runner or a compiler under `repo capacity run` waits below the hard watermark, a `repo` command never does",async()=>{
 const root=fresh(),environment={SEMIO_CAS_ROOT:join(root,"cas"),HOME:root,SEMIO_LANGUAGE:"en"},lines:string[]=[];
 let at=0,sleeps=0,free=3*GIB;
 const running:DiskWatermarkStateV1={version:1,atMs:0,pid:1,mode:"enforce",enabled:true,platform:"darwin",source:"default",level:"hard",gc:{state:"cooling",level:"hard",nextMs:60000},counters:{started:1,escalated:0,cancelled:0,failed:0,futile:1}};
 const ports={partition:()=>({partition:"/v",totalBytes:931*GIB,freeBytes:free}),mount:(path:string)=>path,workspace:root,write:(line:string)=>{lines.push(line);},watermark:{state:()=>({...running,atMs:at}),override:()=>({}),now:()=>at,sleep:async(milliseconds:number)=>{sleeps++;at+=milliseconds;if(sleeps===5)free=40*GIB;}}};
 await waitForHeavyCommandDiskV1(environment,["repo","cache","gc"],ports);
 expect(sleeps).toBe(0);
 await waitForHeavyCommandDiskV1(environment,["/usr/local/bin/bun","journey.ts"],ports);
 expect(sleeps,"it waited although the reclaim cools down").toBe(5);
 expect(lines.some(line=>line.includes("below the hard watermark")&&line.includes("cools down and retries"))).toBe(true);
 expect(lines.at(-1)).toContain("made room");
});

test("the hard reclaim runs as an interactive request and every reclaim leaves a log of its output beside the state",async()=>{
 const seen:Array<Record<string,string>|undefined>=[],levels:string[]=[];
 for(const free of[5*GIB,20*GIB]){
  const controller=createDiskWatermarkV1({role:()=>"coordinator",policy:ENFORCING,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:931*GIB,freeBytes:free}),now:()=>0,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>undefined,publish:()=>undefined,run:async request=>{seen.push(request.environment);levels.push(request.level);return{exitCode:0};}});
  controller.tick("enforce");await idle();
 }
 expect(levels).toEqual(["hard","soft"]);
 expect(seen[0]?.[DISK_WATERMARK_POLICY_V1.priorityEnvironment]).toBe("interactive");
 expect(seen[1]?.[DISK_WATERMARK_POLICY_V1.priorityEnvironment]).toBe("batch");
 const directory=fresh(),script=join(directory,"child.ts"),log=join(directory,"reclaim.log");
 writeFileSync(script,'console.log("scanning");console.error("freed nothing");process.exit(0);');
 await runDiskWatermarkReclaimV1({workspace:directory,environment:process.env,command:[process.execPath,script],log},{hostPartition:"/test-volume",level:"hard",arguments:["cache","gc","--reclaim=1"],signal:new AbortController().signal,spawned:()=>undefined,progress:()=>undefined});
 const text=readFileSync(log,"utf8");
 expect(text).toContain("start host hard partition /test-volume");expect(text).toContain("repo cache gc --reclaim=1");expect(text).toContain("scanning");expect(text).toContain("freed nothing");expect(text).toContain("end exit 0");
});

test("watermark ledger children preserve recovery ownership",async()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dir,"reclaim-child.json"),"utf8")) as {scope:string;args:string[];marker:string|null}[];
 const directory=fresh(),script=join(directory,"marker.js");
 writeFileSync(script,'console.log(JSON.stringify({args:process.argv.slice(2),marker:process.env.SEMIO_DISK_RECOVERY_CHILD??null}));');
 const Ajv=(await import("ajv")).default;
 const check=new Ajv({strictTuples:false}).compile({type:"object",required:["args","marker"],if:{properties:{args:{type:"array",minItems:2,items:[{const:"cache"},{const:"gc"}]}}},then:{properties:{marker:{const:"1"}}},else:{properties:{marker:{type:"null"}}}});
 for(const row of rows.filter(row=>row.scope==="host")){
  const lines:string[]=[];
  const result=await runDiskWatermarkReclaimV1({workspace:directory,environment:{...process.env,SEMIO_DISK_RECOVERY_CHILD:"foreign"},command:[process.execPath,script]},{level:"hard",arguments:row.args,signal:new AbortController().signal,spawned:()=>undefined,progress:line=>{lines.push(line);}});
  expect(result.exitCode).toBe(0);
  const observed=JSON.parse(lines[0]!);
  expect(check(observed)).toBe(true);
  expect(observed).toEqual({args:row.args,marker:row.marker});
 }
});

test("inode watermarks, levels and heavy need are judged like the independent Python model",()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"./🐍️oracle/📇️inodes.py")],{input:JSON.stringify({policy:DISK_WATERMARK_POLICY_V1.inodes,cases:inodeCases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as unknown[],rank={ok:0,soft:1,hard:2};
 inodeCases.forEach((row,at)=>{
  const input=row.input as {totalFiles?:number;freeFiles?:number;previous?:"ok"|"soft"|"hard";byteLevel?:"ok"|"soft"|"hard"},marks=input.totalFiles===undefined?undefined:diskInodeMarksV1(input.totalFiles),inode=diskInodeLevelV1(input.freeFiles,marks,input.previous??"ok"),byte=input.byteLevel??"ok";
  const actual={hardFiles:marks?.hardFiles??null,softFiles:marks?.softFiles??null,level:rank[inode]>rank[byte]?inode:byte,requiredFiles:marks===undefined?null:marks.hardFiles+DISK_WATERMARK_POLICY_V1.inodes.heavyNeedFiles,driver:rank[inode]>rank[byte]?"inodes":"bytes"};
  expect(actual,row.name).toEqual(row.expected as never);expect(oracle[at],row.name).toEqual(row.expected);
 });
});

test("the level is the worse of bytes and inodes and an inode-driven reclaim names the many-small-files trees",()=>{
 const marks=resolveDiskWatermarksV1({platform:"linux",totalBytes:1000*GIB}),inodes={freeFiles:90000,marks:diskInodeMarksV1(5971968)},base={freeBytes:600*GIB,marks,memory:{level:"ok" as const},nowMs:0,mode:"enforce" as const};
 expect(decideDiskWatermarkV1(base)).toEqual({level:"ok",driver:"bytes",action:"none"});
 const decision=decideDiskWatermarkV1({...base,inodes});
 expect(decision).toEqual({level:"hard",driver:"inodes",action:"start",start:"hard"});
 const plan=diskWatermarkReclaimV1("hard",base.freeBytes,marks,DISK_WATERMARK_POLICY_V1,"inodes",inodes);
 expect(plan.reclaimFiles).toBe(inodes.marks.softFiles+inodes.marks.hysteresisFiles-inodes.freeFiles);
 expect(plan.arguments).toEqual(["cache","gc","--resource=inodes",`--reclaim=${plan.reclaimFiles}`,`--area=${DISK_WATERMARK_POLICY_V1.inodes.areas.join(",")}`]);
 expect(diskWatermarkReclaimV1("hard",base.freeBytes,marks).arguments.join(" ")).not.toContain("--resource");
 expect(diskFactsInodeMarksV1({partition:"C:",totalBytes:GIB,freeBytes:GIB})).toBeUndefined();
 expect(decideDiskWatermarkV1({...base,freeBytes:1*GIB,inodes:{freeFiles:10_000_000,marks:diskInodeMarksV1(20_000_000)}}).driver).toBe("bytes");
});

test("an inode-driven reclaim runs `cache gc --resource=inodes` and is judged by the inodes it freed, not by bytes",async()=>{
 const total=5971968,states:DiskWatermarkStateV1[]=[],requests:DiskWatermarkRunRequestV1[]=[];let freeFiles=90000,at=0;
 const controller=createDiskWatermarkV1({role:()=>"coordinator",policy:ENFORCING,platform:"linux",pid:7,facts:()=>({partition:"/home",totalBytes:1000*GIB,freeBytes:600*GIB,totalFiles:total,freeFiles}),now:()=>at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>undefined,publish:state=>{states.push(state);},run:async request=>{requests.push(request);freeFiles+=300000;return{exitCode:0};}});
 at=1000;controller.tick("enforce");await idle();await idle();
 expect(requests.length).toBe(1);
 expect(requests[0]!.arguments.slice(0,3)).toEqual(["cache","gc","--resource=inodes"]);
 expect(requests[0]!.arguments[3]).toMatch(/^--reclaim=\d+$/u);
 const state=controller.state();
 expect(state.driver).toBe("inodes");
 expect(state.last?.outcome).toBe("reclaimed");
 expect(state.last?.freedFiles).toBe(300000);
 expect(isDiskWatermarkStateV1(JSON.parse(JSON.stringify(state)))).toBe(true);
 expect(formatDiskWatermarkStatusV1("en",state,at).join("\n")).toContain("freed 300000 file slots");
});

test("a heavy admission waits for inodes below the hard mark plus the need of the command, with a line in both languages, and `repo capacity status` shows the free inodes",async()=>{
 const total=5971968,marks=resolveDiskWatermarksV1({platform:"linux",totalBytes:1000*GIB}),required=diskInodeMarksV1(total).hardFiles+DISK_WATERMARK_POLICY_V1.inodes.heavyNeedFiles;
 const wait=async(freeFiles:number,language:"en"|"de")=>{const lines:string[]=[];const outcome=await awaitDiskWatermarkV1({facts:()=>({partition:"/home",totalBytes:1000*GIB,freeBytes:600*GIB,totalFiles:total,freeFiles}),marks:()=>marks,state:()=>null,needBytes:GIB,now:()=>0,sleep:async()=>{},report:line=>lines.push(line),language});return{outcome:outcome.outcome,lines};};
 expect((await wait(required,"en")).outcome).toBe("clear");
 expect((await wait(required-1,"en")).outcome).toBe("no-controller");
 const laneNeed=183267,laneRequired=diskInodeMarksV1(total).hardFiles+laneNeed;
 const lane=(freeFiles:number)=>awaitDiskWatermarkV1({facts:()=>({partition:"/home",totalBytes:1000*GIB,freeBytes:600*GIB,totalFiles:total,freeFiles}),marks:()=>marks,state:()=>null,needBytes:0,needFiles:laneNeed,now:()=>0,sleep:async()=>{},report:()=>{}});
 expect((await lane(laneRequired)).outcome).toBe("clear");
 expect((await lane(laneRequired-1)).outcome).toBe("no-controller");
 let at=0;const lines:string[]=[],published={version:1 as const,atMs:0,pid:1,mode:"enforce" as const,enabled:true,platform:"linux",source:"default" as const,level:"hard" as const,gc:{state:"idle" as const},counters:{started:0,escalated:0,cancelled:0,failed:0,futile:0}};
 const result=await awaitDiskWatermarkV1({facts:()=>({partition:"/home",totalBytes:1000*GIB,freeBytes:600*GIB,totalFiles:total,freeFiles:at<2?required-1:required}),marks:()=>marks,state:()=>published,needBytes:GIB,now:()=>at*1000,sleep:async()=>{at++;},report:line=>lines.push(line),language:"both"});
 expect(result.outcome).toBe("waited");
 expect(lines[0]).toContain("waiting for inodes");expect(lines[0]).toContain("es wird auf Inodes gewartet");expect(lines[0]).toContain(String(required));
 const state={...published,volume:{partition:"/home",totalBytes:1000*GIB,freeBytes:600*GIB,totalFiles:total,freeFiles:90000},thresholds:{softBytes:marks.softBytes,hardBytes:marks.hardBytes,targetBytes:marks.targetBytes,softFiles:238880,hardFiles:119440}};
 expect(isDiskWatermarkStateV1(state)).toBe(true);
 expect(formatDiskWatermarkStatusV1("en",state,0).join("\n")).toContain("90000 of 5971968 file slots free");
 expect(formatDiskWatermarkStatusV1("de",state,0).join("\n")).toContain("90000 von 5971968 Dateiplätzen frei");
});

test("the hard level collects the whole machine except the five areas that a worker may not clear yet",()=>{
 const ledger=cacheLedgerV1(),five=["bazel-workspaces","bazel-outputs","bazel-pool","semio-actions","generator-inputs"],marks=resolveDiskWatermarksV1({platform:"darwin",totalBytes:926*GIB}),hard=diskWatermarkReclaimV1("hard",10*GIB,marks,DISK_WATERMARK_POLICY_V1,"bytes",undefined,"coordinator"),soft=diskWatermarkReclaimV1("soft",10*GIB,marks);
 expect(hard.arguments.filter(argument=>argument.startsWith("--area"))).toEqual([]);expect(hard.arguments).toContain("--except="+five.join(","));expect(hard.arguments).toContain("--within=180");
 expect(soft.arguments.some(argument=>argument.startsWith("--except"))).toBe(false);
 for(const id of five)expect(ledger.areas.some(row=>row.id===id),id).toBe(true);
 for(const area of [...DISK_WATERMARK_POLICY_V1.levels.soft.areas,...DISK_WATERMARK_POLICY_V1.inodes.areas])expect(five.includes(area),area).toBe(false);
});

test("watermark ledger children preserve recovery ownership and forward only host backing",async()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dir,"reclaim-child.json"),"utf8")) as {scope:"host"|"image"|"grow";args:string[];marker:string|null;hostPartition:string;backing:string|null}[];
 const directory=fresh(),script=join(directory,"marker.js");
 writeFileSync(script,'console.log(JSON.stringify({args:process.argv.slice(2),marker:process.env.SEMIO_DISK_RECOVERY_CHILD??null,backing:process.env.SEMIO_CHECKOUT_RECLAIM_BACKING??null}));');
 const Ajv=(await import("ajv")).default;
 const check=new Ajv({strictTuples:false}).compile({type:"object",required:["args","marker"],if:{properties:{args:{type:"array",minItems:2,items:[{const:"cache"},{const:"gc"}]}}},then:{properties:{marker:{const:"1"}}},else:{properties:{marker:{type:"null"}}}});
 for(const row of rows.filter(row=>row.scope==="host")){
  const lines:string[]=[];
  const result=await runDiskWatermarkReclaimV1({workspace:directory,environment:{...process.env,SEMIO_DISK_RECOVERY_CHILD:"foreign",SEMIO_CHECKOUT_RECLAIM_BACKING:"/inherited"},command:[process.execPath,script]},{hostPartition:row.hostPartition,level:"hard",arguments:row.args,signal:new AbortController().signal,spawned:()=>undefined,progress:line=>{lines.push(line);}});
  expect(result.exitCode).toBe(0);
  const observed=JSON.parse(lines[0]!);
  expect(check(observed)).toBe(true);
  expect(observed).toEqual({args:row.args,marker:row.marker,backing:row.backing});
 }
});

