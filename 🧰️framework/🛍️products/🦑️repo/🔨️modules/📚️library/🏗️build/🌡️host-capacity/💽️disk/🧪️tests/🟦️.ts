/** 🧪️ Contract: a heavy command is admitted to the cache partition before it writes anything. Above the high share a collection starts in the background, at the critical share the command waits for it (with a localized progress line) and is refused with the typed `disk.low-space` refusal when that frees too little, the partition of another workspace is held to the same critical share, and a light or foreign environment is left alone. */
import {afterAll,expect,spyOn,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {renderRepoErrorV1,isRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {createCasGuardV1,resetCasGuardsV1} from "../../../🗄️cas/🚦️guard/🟦️.ts";
import type {CasCollectionV1} from "../../../🗄️cas/🧹️collector/🟦️.ts";
import type {CasPartitionV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {withBuildCapacityV1} from "../../🟦️.ts";
import {admitBuildDiskV1,expectedDiskGrowthBytesV1} from "../🟦️.ts";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import recheck from "./🧫️recovery-recheck.json" with {type:"json"};
import recheckSchema from "./🧬️recovery-recheck.json" with {type:"json"};
import settlementCases from "./🧫️settled-read.json" with {type:"json"};
import settlementSchema from "./🧬️settled-read.json" with {type:"json"};
import {CAS_BUDGET_V1,CAS_RESERVE_FACTOR_V1} from "../../../🗄️cas/🧬️schema/🟦️.ts";
import {DISK_WRITERS_V1} from "../../🧹️disk-recovery/🟦️.ts";
import {casPartitionBudgetV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {CACHE_SIZE_FILE_V1,cacheAreaBudgetBytesV1,cacheLedgerV1,cacheRootDirectoryV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import * as realDiskRecovery from "../../🧹️disk-recovery/🔌️real/🟦️.ts";
import fixture from "../../🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🔣️receipts.json" with {type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"disk-admit-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const MIB=1024*1024;
const stub:CasCollectionV1={status:"collected",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{totalBytes:0,protectedBytes:0,candidateBytes:0,plannedBytes:0,keptBytes:0,shortfallBytes:0,capShortfallBytes:0,partitionShortfallBytes:0,needBytes:0},byReason:{age:0,area:0,host:0}};
const volume=(freeMiB:number,name="/volume"):CasPartitionV1=>({partition:name,totalBytes:1000*MIB,freeBytes:freeMiB*MIB});
const real=(language:"en"|"de")=>{const root=fresh();return{SEMIO_CAS_ROOT:join(root,"cas"),HOME:root,SEMIO_LANGUAGE:language};};

test("overlapping deferred relief reuses only an unchanged complete volume observation",async()=>{
 const rows=JSON.parse(await Bun.file(join(import.meta.dir,"🧫️deferred-dedupe.json")).text()) as {id:string;afterGiB:number;needSecondGiB:number;failed:boolean;volumeChanged:boolean;expectedRuns:number}[],db=new Database(":memory:"),GIB=1024**3;
 for(const row of rows){
  const environment=real("en");let free=11*GIB,partition="/vol",runs=0;const measure=()=>({partition,totalBytes:100*GIB,freeBytes:free}),guard={admit:async()=>{}} as never,base=DISK_WRITERS_V1.find(item=>item.relief==="host"&&item.collector!=="manual")!,writers=[{row:base,root:"/fake",measure:()=>0,collect:async()=>{runs++;if(row.failed)throw Error("incomplete");return 0;}}],common={guard,partition:measure,mount:()=>"/same",workspace:environment.HOME,writers,write:()=>{}};
  const first=await admitBuildDiskV1(environment,{...common,expectedBytes:4*GIB}),second=await admitBuildDiskV1(environment,{...common,expectedBytes:row.needSecondGiB*GIB});await first();free=row.afterGiB*GIB;if(row.volumeChanged)partition="/other";await second();
  const oracle=(db.query("select case when ?1=0 and ?2=0 and ?3>=11 and ?4<=4 then 1 else 2 end as runs").get(row.failed,row.volumeChanged,row.afterGiB,row.needSecondGiB) as {runs:number}).runs;expect(row.expectedRuns,row.id).toBe(oracle);expect(runs,row.id).toBe(row.expectedRuns);
 }
 db.close();
});

test("a later independent relief does not reuse an old pass and cancellation is not a pass",async()=>{
 const environment=real("en"),GIB=1024**3,measure=()=>({partition:"/vol",totalBytes:100*GIB,freeBytes:11*GIB}),guard={admit:async()=>{}} as never,base=DISK_WRITERS_V1.find(item=>item.relief==="host"&&item.collector!=="manual")!;let runs=0,abort:AbortController|undefined;
 const writers=[{row:base,root:"/fake",measure:()=>0,collect:async()=>{runs++;abort?.abort();return 0;}}],common={guard,partition:measure,mount:()=>"/same",workspace:environment.HOME,writers,write:()=>{},expectedBytes:4*GIB};
 const first=await admitBuildDiskV1(environment,common);await first();const later=await admitBuildDiskV1(environment,common);await later();expect(runs).toBe(2);
 abort=new AbortController();const cancelled=await admitBuildDiskV1(environment,{...common,signal:abort.signal}),other=await admitBuildDiskV1(environment,common);await cancelled();abort=undefined;await other();expect(runs).toBe(4);
});

test("foreground recovery does not retire its own later deferred relief",async()=>{
 const environment=real("en"),GIB=1024**3,guard={admit:async()=>{}} as never,base=DISK_WRITERS_V1.find(item=>item.relief==="host"&&item.collector!=="manual")!;let free=5*GIB,runs=0;
 const writers=[{row:base,root:"/fake",measure:()=>0,collect:async()=>{runs++;free=11*GIB;return 0;}}],relief=await admitBuildDiskV1(environment,{guard,partition:()=>({partition:"/vol",totalBytes:100*GIB,freeBytes:free}),mount:()=>"/same",workspace:environment.HOME,writers,write:()=>{},expectedBytes:4*GIB});
 expect(runs).toBe(1);await relief();expect(runs).toBe(2);
});

test("a partition at its critical share makes the command wait for the collection and refuses it with the typed refusal, naming the partition, the free bytes and the gc command in both languages",async()=>{
 for(const [language,refusal] of [["en","Partition /volume has only 10 MiB free (99% used, limit 97%)"],["de","Partition /volume hat nur noch 10 MiB frei (99 % belegt, Grenze 97 %)"]] as const){
  resetCasGuardsV1();
  const environment=real(language);let collects=0;
  const guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:()=>volume(10),usage:async()=>0,collect:async()=>{collects++;return stub;}});
  const failure=await admitBuildDiskV1(environment,{guard,partition:()=>volume(10),mount:path=>path,workspace:environment.HOME}).then(()=>{throw Error("expected a refusal");},reason=>reason);
  expect(collects).toBe(1);expect(isRepoErrorV1(failure)).toBe(true);expect(failure.key).toBe("process.disk.low-space");expect(failure.code).toBe("refused");
  const text=renderRepoErrorV1(failure,language);expect(text).toContain(refusal);expect(text).toContain("repo cache cas gc");
 }
});

test("the default guard says that it waits for the collection, naming the partition in the language of the environment",async()=>{
 for(const [language,line] of [["en","Partition /volume is 99% used (limit 97%): freeing the least recently used cache objects"],["de","Partition /volume ist zu 99 % belegt (Grenze 97 %): die am längsten ungenutzten Cache-Objekte"]] as const){
  resetCasGuardsV1();
  const environment=real(language),lines:string[]=[];
  const failure=await admitBuildDiskV1(environment,{partition:()=>volume(10),mount:path=>path,write:text=>lines.push(text),workspace:environment.HOME}).then(()=>undefined,reason=>reason);
  expect(lines.some(text=>text.startsWith(line))).toBe(true);expect(failure.key).toBe("process.disk.low-space");
 }
});

test("a partition above its high share starts the collection in the background and the command goes on",async()=>{
 resetCasGuardsV1();
 const environment=real("en");let collects=0;
 const guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:()=>volume(80),usage:async()=>0,collect:async()=>{collects++;return stub;}});
 await admitBuildDiskV1(environment,{guard,partition:()=>volume(80),mount:path=>path,workspace:environment.HOME});await guard.settle();expect(collects).toBe(1);
});

test("the partition of another workspace is held to the critical share too, and the same partition is judged once",async()=>{
 resetCasGuardsV1();
 const environment=real("en"),guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:()=>volume(500),usage:async()=>0,collect:async()=>stub});
 const other=await admitBuildDiskV1(environment,{guard,partition:path=>path===environment.HOME?volume(10,"/elsewhere"):volume(500),mount:path=>path===environment.HOME?"/elsewhere":"/cache",workspace:environment.HOME}).then(()=>undefined,reason=>reason);
 expect(other.key).toBe("process.disk.low-space");expect(renderRepoErrorV1(other,"en")).toContain("Partition /elsewhere");
 await admitBuildDiskV1(environment,{guard,partition:()=>volume(500),mount:()=>"/same",workspace:environment.HOME});
});

test("an environment that is no real user session leaves the host alone, and the door refuses before it grants capacity",async()=>{
 resetCasGuardsV1();
 await admitBuildDiskV1({},{partition:()=>volume(1),mount:path=>path});
 const directory=fresh(),environment={...real("en"),SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
 let ran=false,samples=0;
 const sample=async()=>{
  samples++;
  const host:HostSampleV1={version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:0};
  return {host,swappedOutMegabytes:0};
 };
 const admission={directory,policy,strip:(args:readonly string[])=>args,tool:"bazel",write:()=>undefined,sample,observe:async()=>500};
 const guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:()=>volume(10),usage:async()=>0,collect:async()=>stub});
 const failure=await withBuildCapacityV1(["run","@x/y:build","--parallel=2"],environment,async()=>{ran=true;},{...admission,disk:{guard,partition:()=>volume(10),mount:path=>path}}).then(()=>undefined,reason=>reason);
 expect(ran).toBe(false);expect(failure.key).toBe("process.disk.low-space");expect(samples).toBe(0);
 const roomy=createCasGuardV1({root:environment.SEMIO_CAS_ROOT+"2",partition:()=>volume(500),usage:async()=>0,collect:async()=>stub});
 await withBuildCapacityV1(["run","@x/y:build","--parallel=2"],environment,async()=>{ran=true;},{...admission,disk:{guard:roomy,partition:()=>volume(500),mount:()=>"/same"}});
 expect(ran).toBe(true);expect(samples).toBeGreaterThan(0);
});

test("the expected growth of a command counts before it starts: a partition 96% used admits nothing that would cross 97%, while a no-growth command is admitted",async()=>{
 resetCasGuardsV1();
 const environment=real("en");
 const measured=()=>volume(40);
 await admitBuildDiskV1(environment,{guard:createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:measured,usage:async()=>0,collect:async()=>stub}),partition:measured,mount:path=>path,workspace:environment.HOME,expectedBytes:0});
 resetCasGuardsV1();
 const failure=await admitBuildDiskV1(environment,{guard:createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:measured,usage:async()=>0,collect:async()=>stub}),partition:measured,mount:path=>path,workspace:environment.HOME,expectedBytes:20*MIB}).then(()=>undefined,reason=>reason);
 expect(failure?.key).toBe("process.disk.low-space");
});

test("expected growth: 4 GiB for a Cargo build, an explicit environment value wins, other classes expect nothing",()=>{
 expect(expectedDiskGrowthBytesV1({},"cargo")).toBe(4*1024**3);
 expect(expectedDiskGrowthBytesV1({},"show")).toBe(0);
 expect(expectedDiskGrowthBytesV1({SEMIO_BUILD_EXPECTED_DISK_BYTES:"123"},"cargo")).toBe(123);
 expect(expectedDiskGrowthBytesV1({SEMIO_BUILD_EXPECTED_DISK_BYTES:"junk"},"cargo")).toBe(4*1024**3);
});


test("automatic build intake carries same-volume in-place reclaim pressure and the existing reserve",async()=>{
 resetCasGuardsV1();
 const environment=real("en"),sample=fixture.buildIngress,GIB=1024**3;
 const needed=sample.needGiB*GIB;
 using oracle=new Database(":memory:");
 const {target}=oracle.query("select ?1+?2*?3 target").get(needed,CAS_BUDGET_V1.largestNeedBytes,CAS_RESERVE_FACTOR_V1) as {target:number};
 const cacheMount=join(environment.HOME,"measured-cache-volume"),workspace=join(environment.HOME,"separate-workspace");
 let free=sample.startGiB*GIB,runs=0,mounted=cacheMount;
 const measure=(path:string):CasPartitionV1=>path===environment.SEMIO_CAS_ROOT?{partition:mounted,totalBytes:sample.totalGiB*GIB,freeBytes:free}:{partition:workspace,totalBytes:sample.totalGiB*GIB,freeBytes:sample.otherGiB*GIB};
 const guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:measure,usage:async()=>0,collect:async()=>stub});
 const writers=spyOn(realDiskRecovery,"realDiskWritersV1").mockImplementation(context=>{
  expect(context.reclaimPressure).toMatchObject({path:cacheMount,requiredFreeBytes:target});
  expect(context.pressure).toBeUndefined();
  expect(context.reclaimPressure?.freeBytes()).toBe(sample.startGiB*GIB);
  const row=DISK_WRITERS_V1.find(row=>row.id==="image-slack")!;
  return[{row,root:workspace,measure:()=>0,collect:async({needBytes})=>{
   expect(needBytes).toBe(target-sample.startGiB*GIB);
   mounted=workspace;
   expect(context.reclaimPressure?.freeBytes()).toBeUndefined();
   mounted=cacheMount;
   free=target;
   expect(context.reclaimPressure?.freeBytes()).toBe(target);
   runs++;return needBytes;
  }}];
 });
 try{await admitBuildDiskV1(environment,{guard,partition:measure,mount:path=>measure(path).partition,workspace,expectedBytes:needed,write:()=>{}});}
 finally{writers.mockRestore();}
 expect(runs).toBe(1);
});


test("a recovery that only keeps the reserve runs no collector while the command is admitted and runs after the command through the returned relief, a recovery below the cushion still runs first",async()=>{
 resetCasGuardsV1();
 const environment=real("en"),GIB=1024**3,total=256*GIB,budget=casPartitionBudgetV1(total);
 const workspace=join(environment.HOME,"ws");let free=0,runs=0;
 const measure=(path:string):CasPartitionV1=>path===environment.SEMIO_CAS_ROOT?{partition:"/cache",totalBytes:total,freeBytes:free}:{partition:workspace,totalBytes:total,freeBytes:total/2};
 const guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT,partition:measure,usage:async()=>0,collect:async()=>stub});
 const row=DISK_WRITERS_V1.find(candidate=>candidate.floor===true&&candidate.relief==="host")!,collect=async()=>{runs++;free=total/2;return 1;};
 const ports={guard,partition:measure,mount:(path:string)=>measure(path).partition,workspace,expectedBytes:0,write:()=>{},writers:[{row,root:workspace,measure:()=>0,collect}]};
 free=Math.ceil((budget.cushionBytes+budget.reserveBytes)/2);
 const relief=await admitBuildDiskV1(environment,ports);
 expect(runs).toBe(0);
 await relief();expect(runs).toBe(1);await relief();expect(runs).toBe(1);
 free=Math.floor(budget.cushionBytes/2);runs=0;
 const none=await admitBuildDiskV1(environment,ports);
 expect(runs).toBe(1);await none();expect(runs).toBe(1);
});

const collectorOfV1=<W extends {collect?:(...args:never[])=>unknown}>(writer:W):NonNullable<W["collect"]>=>{if(writer.collect===undefined)throw Error("Disk writer collector required");return writer.collect.bind(writer) as NonNullable<W["collect"]>;};
test("the background ledger collector starts only when the size ledger records an area over its budget and then collects only those areas",async()=>{
 const ledger=cacheLedgerV1(),area=ledger.areas.find(candidate=>candidate.collect!==undefined&&cacheAreaBudgetBytesV1(ledger,candidate)!==null)!,budget=cacheAreaBudgetBytesV1(ledger,area)!;
 const row=DISK_WRITERS_V1.find(candidate=>candidate.collector==="ledger"&&candidate.relief==="host")!;
 for(const [factor,expected] of [[0.5,0],[2,1]] as const){
  const root=fresh(),directory=cacheRootDirectoryV1(root,ledger,"repository");mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,CACHE_SIZE_FILE_V1),JSON.stringify({version:1,records:{[area.id]:{usedBytes:Math.round(budget*factor),partial:false,atMs:1}}}));
  const calls:(string|undefined)[]=[],writer=realDiskRecovery.realDiskWritersV1({workspace:root,home:root,tmp:root,uid:0,environment:{},background:true,ledger:async(_signal,_need,areas)=>{calls.push(areas);}},[row])[0]!;
  await collectorOfV1(writer)({needBytes:1,signal:undefined as never});
  expect(calls.length).toBe(expected);if(expected)expect(calls[0]).toBe(area.id);
 }
 const root=fresh(),calls:(string|undefined)[]=[],blocking=realDiskRecovery.realDiskWritersV1({workspace:root,home:root,tmp:root,uid:0,environment:{},ledger:async(_signal,_need,areas)=>{calls.push(areas);}},[row])[0]!;
 await collectorOfV1(blocking)({needBytes:1,signal:undefined as never});expect(calls.length).toBe(1);
});


test("disk recovery rechecks the same volume after asynchronous consumer inventory",async()=>{
 const GIB=1024**3,total=256*GIB,need=4*GIB,budget=casPartitionBudgetV1(total),threshold=need+budget.cushionBytes;
 const validate=new Ajv().compile(recheckSchema);expect(validate(recheck),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:"),oracle=db.query("SELECT ? = 1 AND ? >= ? AS admitted");
 for(const row of recheck.cases){
  resetCasGuardsV1();const environment=real("en"),workspace=join(environment.HOME,"ws");let free=threshold-1024,partition="/cache";
  const measure=():CasPartitionV1=>({partition,totalBytes:total,freeBytes:free});
  const guard={admit:async()=>({action:"allow"})} as never;
  const writer={row:DISK_WRITERS_V1.find(candidate=>candidate.floor===true&&candidate.relief==="host")!,root:workspace,collect:async()=>0,measure:async()=>{free=threshold+row.offset;partition=row.sameVolume?"/cache":"/foreign";return 100;}};
  const observed=await admitBuildDiskV1(environment,{guard,partition:measure,mount:()=>"/cache",workspace,expectedBytes:need,write:()=>{},writers:[writer]}).then(()=>true,()=>false);
  expect(Boolean((oracle.get(Number(row.sameVolume),threshold+row.offset,threshold) as {admitted:number}).admitted),row.name).toBe(row.admit);
  expect(observed,row.name).toBe(row.admit);
 }
 db.close();
});


test("disk admission judges its own fresh volume after recovery completes",async()=>{
 const GIB=1024**3,total=256*GIB,need=4*GIB,threshold=need+casPartitionBudgetV1(total).cushionBytes;
 const db=new Database(":memory:"),oracle=db.query("SELECT ? >= ? AS admitted");
 for(const row of recheck.boundaryCases){
  resetCasGuardsV1();const environment=real("en"),workspace=join(environment.HOME,"ws");let reads=0;
  const measure=():CasPartitionV1=>({partition:"/cache",totalBytes:total,freeBytes:threshold+(++reads<=3?-1024:reads===4?row.recoveryOffset:row.lastOffset)});
  const writer={row:DISK_WRITERS_V1.find(candidate=>candidate.floor===true&&candidate.relief==="host")!,root:workspace,collect:async()=>0,measure:async()=>100};
  const observed=await admitBuildDiskV1(environment,{guard:{admit:async()=>({action:"allow"})} as never,partition:measure,mount:()=>"/cache",workspace,expectedBytes:need,write:()=>{},writers:[writer]}).then(()=>true,()=>false);
  expect(Boolean((oracle.get(threshold+row.lastOffset,threshold) as {admitted:number}).admitted),row.name).toBe(row.admit);expect(observed,row.name).toBe(row.admit);expect(reads).toBeGreaterThanOrEqual(5);
 }
 db.close();
});


test("coalesced disk callers retain their own required cushion",async()=>{
 const GIB=1024**3,total=256*GIB,small=4*GIB,large=8*GIB,cushion=casPartitionBudgetV1(total).cushionBytes;
 resetCasGuardsV1();const environment=real("en"),workspace=join(environment.HOME,"ws"),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();let free=0,runs=0;
 const measure=():CasPartitionV1=>({partition:"/cache",totalBytes:total,freeBytes:free});
 const writer={row:DISK_WRITERS_V1.find(candidate=>candidate.floor===true&&candidate.relief==="host")!,root:workspace,collect:async()=>{runs++;entered.resolve();await release.promise;free=small+cushion+1;return 0;},measure:async()=>0};
 const ports={guard:{admit:async()=>({action:"allow"})} as never,partition:measure,mount:()=>"/cache",workspace,write:()=>{},writers:[writer]};
 const first=admitBuildDiskV1(environment,{...ports,expectedBytes:small});await entered.promise;
 const second=admitBuildDiskV1(environment,{...ports,expectedBytes:large});release.resolve();
 const [a,b]=await Promise.allSettled([first,second]);expect(a.status).toBe("fulfilled");expect(b.status).toBe("rejected");expect(runs).toBe(1);
});

test("disk recovery propagates cancellation during consumer inventory",async()=>{
 const GIB=1024**3,total=256*GIB,environment=real("en"),controller=new AbortController(),workspace=join(environment.HOME,"ws");
 const writer={row:DISK_WRITERS_V1.find(candidate=>candidate.floor===true&&candidate.relief==="host")!,root:workspace,collect:async()=>0,measure:async()=>{controller.abort();return 100;}};
 await expect(admitBuildDiskV1(environment,{guard:{admit:async()=>({action:"allow"})} as never,partition:()=>({partition:"/cache",totalBytes:total,freeBytes:0}),mount:()=>"/cache",workspace,expectedBytes:4*GIB,write:()=>{},writers:[writer],signal:controller.signal})).rejects.toBeDefined();
});

test("only a settled read leaves reserve maintenance to the disk owner",async()=>{
 const validate=new Ajv({strict:true}).compile(settlementSchema);expect(validate(settlementCases),JSON.stringify(validate.errors)).toBe(true);
 using db=new Database(":memory:");
 const oracle=db.query(`SELECT CASE WHEN ?1 = 'critical' THEN '["collector","guard","body"]'
  WHEN ?2 = 'read' AND ?3 AND ?4 = 0 THEN '["guard","body"]' ELSE '["guard","body","collector"]' END AS events`);
 const total=256*1024**3,budget=casPartitionBudgetV1(total),collector=DISK_WRITERS_V1.find(row=>row.floor===true&&row.relief==="host")!;
 for(const row of settlementCases){
  const environment={...real("en"),SEMIO_HOST_CAPACITY:"off"},events:string[]=[],failure=new Error(row.id);
  let free=row.pressure==="critical"?budget.cushionBytes-1:Math.ceil((budget.cushionBytes+budget.reserveBytes)/2);
  const disk={workspace:environment.HOME,expectedBytes:(row.growth??0)*MIB,guard:{admit:async()=>{events.push("guard");}} as never,
   partition:()=>({partition:"/fixture",totalBytes:total,freeBytes:free}),mount:()=>"/fixture",
   writers:[{row:collector,root:environment.HOME,measure:()=>0,collect:async()=>{events.push("collector");free=total/2;return 0;}}]};
  const result=await withBuildCapacityV1(["graph","--graph-policy=current"],environment,async()=>{
   events.push("body");if(!row.success)throw failure;return "settled";
  },{admitDeferred:true,disk,write:()=>{},...row.effect==="undeclared"?{}:{settledRead:()=>row.effect==="read"}}).catch(reason=>reason);
  expect(result,row.id).toBe(row.success?"settled":failure);
  expect(JSON.parse((oracle.get(row.pressure,row.effect,Number(row.success),row.growth??0) as {events:string}).events),row.id).toEqual(row.order);
  expect(events,row.id).toEqual(row.order);
 }
});
