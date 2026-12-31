/** 🧭️ Contract: a call that no release could have served in any reading of `wait.starvedMilliseconds` is told so; one reading with the room, a break in the readings, a quiet request and a need the machine can give keep it waiting. The pure rule equals an independent Python reading over g1-m18's figures, and a real holder refuses with the wanted and the possible memory.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../🎫️gate/🟦️.ts (`acquireHostCapacityV1`)
 * @see ../../⛓️hold-and-wait/🟦️.ts (`hostOutOfReachV1`) */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import {hostOutOfReachExemptV1,hostOutOfReachV1,hostRoomElsewhereV1,type HostOutOfReachV1} from "../../⛓️hold-and-wait/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import m18 from "./🧫️fixtures/📇️m18.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));

test("the second of the refusal and the most seen equal the independent Python reading on every world",()=>{
 const done=Bun.spawnSync([python,"-I",oracle]);
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 const found=fixture.worlds.map(world=>{
  let seen:HostOutOfReachV1|undefined;const blips=new Map(world.blips as [number,number][]);
  for(let second=0;second<=world.untilSeconds;second+=fixture.everySeconds){
   if((world.silences as [number,number][]).some(([low,high])=>low<second&&second<high))continue;
   seen=hostOutOfReachV1(seen,{atMs:second*1000,leastMegabytes:fixture.leastMegabytes,reachableMegabytes:blips.get(second)??world.reachable,gapMilliseconds:fixture.gapSeconds*1000});
   if(seen!==undefined&&seen.seenMs-seen.sinceMs>=fixture.windowSeconds*1000)return {second,most:seen.mostMegabytes};
  }
  return null;
 });
 expect(found).toEqual(JSON.parse(new TextDecoder().decode(done.stdout)).worlds);
});

const {gate}=fixture;
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,load:{...decisionFixture.policy.load,overrideAfterMilliseconds:600000},wait:{...decisionFixture.policy.wait,pollMilliseconds:20,progressMilliseconds:100,heartbeatMilliseconds:40,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000,starvedMilliseconds:gate.windowMilliseconds,unreachableMilliseconds:600000,unreachableYieldMilliseconds:1000}});
const host=(available:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:64,totalMegabytes:gate.totalMegabytes,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null});
const request=(megabytes:number,quiet:boolean,perJob=false,preferredJobs=1):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs,fixedMegabytes:perJob?0:megabytes,perJobMegabytes:perJob?megabytes:0,cpuPerJob:1,...quiet?{quiet:true}:{}});

test.each(gate.cases)("a real holder: $name",async row=>{
 const directory=mkdtempSync(join(tmpdir(),"out-of-reach-")),stop=new AbortController();let available=gate.startMegabytes;
 mkdirSync(join(directory,"v1","origins","g1-roomy"),{recursive:true});writeFileSync(join(directory,"v1","origins","g1-roomy","waiters.json"),JSON.stringify({atMs:Date.now(),count:0,grantableMegabytes:gate.elsewhereMegabytes}));
 const lines:string[]=[],offered="perJob" in row;
 const options=(asked:HostRequestV1,signal:AbortSignal)=>({directory,policy:offered?readHostCapacityPolicyV1({...policy,wait:{...policy.wait,unreachableMilliseconds:gate.shrinkAfterMilliseconds}}):policy,request:asked,control:{signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8",SEMIO_FLEET_STORE_ROOT:directory},write:(line:string)=>lines.push(line),sample:async()=>({host:host(available),swappedOutMegabytes:0}),observe:async()=>gate.heldMegabytes,waited:()=>0,children:()=>[1]});
 try{
  await withHostCapacityV1(options(request(gate.heldMegabytes,false),stop.signal),async()=>{
   await Bun.sleep(200);available=gate.availableMegabytes;
   const started=Date.now(),waiting=new AbortController(),behind=setTimeout(()=>waiting.abort(Error("still waiting")),3*gate.windowMilliseconds);
   const blip=row.blip?setTimeout(()=>{available=gate.blipMegabytes;setTimeout(()=>{available=gate.availableMegabytes;},200);},gate.windowMilliseconds/2):undefined;
   const opening="opens" in row?setTimeout(()=>{available=gate.startMegabytes;},2*gate.windowMilliseconds):undefined;
   const outcome=await withHostCapacityV1(options({...request(row.need,row.quiet,offered||"preferredJobs" in row,"preferredJobs" in row?row.preferredJobs:1),..."queuedAgoMilliseconds" in row?{queuedSinceMs:started-row.queuedAgoMilliseconds!}:{}},waiting.signal),async()=>"started").then(value=>value,(error:Error)=>error.message);
   clearTimeout(behind);clearTimeout(blip);clearTimeout(opening);
   if(row.refused){expect(outcome).toContain(`at least ${row.need} MB`);expect(outcome).toContain("so it stops waiting");expect(Date.now()-started).toBeGreaterThanOrEqual(gate.windowMilliseconds);expect(outcome).toContain("fewer jobs at once");expect(outcome).toContain(`g1-roomy has ${gate.elsewhereMegabytes} MB free now`);if(row.blip)expect(Date.now()-started).toBeGreaterThan(gate.windowMilliseconds*3/2);}
   else{expect(outcome).not.toContain("so it stops waiting");if("opens" in row)expect(outcome).toBe("started");if(offered)expect(lines.join("\n")).toContain("MB");if(row.blip)expect(Date.now()-started).toBeGreaterThan(gate.windowMilliseconds*3/2);}
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);

test("a machine is named only from a fresh published line with the room: fewest waiting calls first",()=>{
 const directory=mkdtempSync(join(tmpdir(),"elsewhere-"));
 try{
  for(const row of fixture.published){mkdirSync(join(directory,"v1","origins",row.machine),{recursive:true});writeFileSync(join(directory,"v1","origins",row.machine,"waiters.json"),JSON.stringify({atMs:1000000-row.ageSeconds*1000,count:row.count,grantableMegabytes:row.room}));}
  for(const row of fixture.asked)expect(hostRoomElsewhereV1({SEMIO_FLEET_STORE_ROOT:directory},row.need,1000000)?.machine??null).toEqual(row.machine);
  expect(hostRoomElsewhereV1({},1,1000000)).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.each(fixture.kinds)("left alone or not: $name",row=>{
 expect(hostOutOfReachExemptV1({...request(1000,false),...row.request} as HostRequestV1,row.upgrade)).toBe(row.leftAlone);
});

test("the calls behind a head that cannot be served start before and after it is told so",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"behind-"));let available=gate.startMegabytes;const order:string[]=[];
 const options=(asked:HostRequestV1,signal:AbortSignal=new AbortController().signal)=>({directory,policy,request:asked,control:{signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(available),swappedOutMegabytes:0}),observe:async()=>gate.heldMegabytes,waited:()=>0,children:()=>[1]});
 try{
  await withHostCapacityV1(options(request(gate.heldMegabytes,false)),async()=>{
   await Bun.sleep(200);available=gate.behind.availableMegabytes;
   const given=new AbortController(),patience=setTimeout(()=>given.abort(Error("still waiting")),4*gate.windowMilliseconds),head=withHostCapacityV1(options(request(gate.behind.headMegabytes,false),given.signal),async()=>"started").then(value=>value,(error:Error)=>error.message.includes("so it stops waiting")?"refused":error.message).finally(()=>clearTimeout(patience)).then(value=>{order.push("head "+value);});
   await Bun.sleep(200);
   const small=async(name:string)=>{await withHostCapacityV1(options(request(gate.behind.smallMegabytes,false)),async()=>{order.push(name);});};
   await small("small before");await head;await small("small after");
  });
  expect(order).toEqual(["small before","head refused","small after"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);

test("g1-m18's published records: who could never be served, as the independent Python reading says",()=>{
 const done=Bun.spawnSync([python,"-I",oracle]),expected=(JSON.parse(new TextDecoder().decode(done.stdout)) as {m18:{reachable:number;outOfReach:boolean[]}}).m18,now=1e10,{assumed}=m18;
 const real=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,floorBasisPoints:1500,floorMinimumMegabytes:1536,floorMaximumMegabytes:4096,budgetBasisPoints:10000,interactiveReserveBasisPoints:2500,interactiveReserveMinimumMegabytes:2048,interactiveReserveMaximumMegabytes:8192},wait:{...decisionFixture.policy.wait,persistentOperations:m18.persistentOperations}});
 const ledger=m18.grants.map((row,at)=>({id:"grant-of-m18-"+String(at).padStart(4,"0"),operation:row.operation,jobs:1,cpu:1,reservedMegabytes:row.bookedMegabytes,observedMegabytes:row.observedMegabytes,admittedAtMs:now-1000*row.ageSeconds,priority:row.priority,pid:100+at,startMs:1,bootAtMs:1}));
 const waiters=m18.waiters.map((row,at)=>({request:{id:"wait-of-m18-"+String(at).padStart(4,"0"),operation:row.operation,priority:row.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:row.wantedMegabytes,perJobMegabytes:0,cpuPerJob:1,...row.leastMegabytes<row.wantedMegabytes?{minimumMegabytes:row.leastMegabytes}:{}},pid:500+at,startMs:1,arrivedAtMs:now-1000*row.waitingSeconds}));
 const seen=evaluateHostCapacityV1(real,{version:1,atMs:now,platform:"darwin",cores:assumed.cores,totalMegabytes:assumed.totalMegabytes,availableMegabytes:m18.grantableMegabytes+assumed.floorMegabytes,pressure:"normal",swapUsedMegabytes:assumed.swapUsedMegabytes,swapOutMegabytesPerSecond:0,load:assumed.load,openFiles:null,openFilesMaximum:null,attachedImages:null},ledger as never,waiters as never,now);
 expect(seen.floorMegabytes).toBe(assumed.floorMegabytes);
 expect(seen.reachableMegabytes).toBe(expected.reachable);
 expect(m18.waiters.map(row=>hostOutOfReachV1(undefined,{atMs:0,leastMegabytes:row.leastMegabytes,reachableMegabytes:seen.reachableMegabytes,gapMilliseconds:1})!==undefined)).toEqual(expected.outOfReach);
 expect(expected.outOfReach.filter(Boolean)).toHaveLength(2);
});
