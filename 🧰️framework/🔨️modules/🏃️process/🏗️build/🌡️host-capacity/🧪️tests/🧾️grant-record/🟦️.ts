import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {HostCapacityRefusedV1,hostCapacityErrorV1,hostGrowthLabelV1,isHostCapacityV1,newHostCapacityIdV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostSampleV1} from "../../🟦️.ts";
import {hostShapeLimitMegabytesV1} from "../../🧶️reshape/🟦️.ts";
import {hostLaneGrantV1} from "../../📏️decision/🟦️.ts";
import {tryHoldHostCapacityV1} from "../../🎫️gate/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ Every grant row a writer of the gate leaves on disk is read back by the current reader: the row is exactly a schema `Grant`, its measurements live in the `<id>.stats` sidecar (`GrantStats`), and `readHostCapacityStatusV1` lists it instead of refusing it as unrecognized. */
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hcg-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const request=(over:object)=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:2000,perJobMegabytes:0,cpuPerJob:1,...over});
const options=(directory:string,over:object):HostCapacityOptionsV1=>({directory,policy,request:request({}),control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),...over});
const read=(path:string)=>JSON.parse(readFileSync(path,"utf8")) as Record<string,unknown>;

test("the ledger preserves an incoming lent grant outside the light lane",async()=>{
 const directory=fresh(),at=Date.now(),lane={megabytes:1024,maximumRequestMegabytes:1024};
 const base=options(directory,{now:()=>at,sample:async()=>({host:{...host,atMs:at},swappedOutMegabytes:0})});
 const lent={...base.request,priority:"lent" as const,fixedMegabytes:512,retainReservation:true};
 const check=async()=>{
  const row=read(join(directory,"grants",lent.id+".json"));
  expect(row.priority).toBe(lent.priority);
  const status=await readHostCapacityStatusV1(base);
  const grant=status.grants.find(grant=>grant.id===lent.id);
  expect(grant?.priority).toBe(lent.priority);
  using oracle=new Database(":memory:");
  const result=oracle.query<{occupies:number},[string,number,number]>("SELECT ? != 'lent' AND ? <= ? AS occupies").get(lent.priority,lent.fixedMegabytes,lane.maximumRequestMegabytes);
  expect(hostLaneGrantV1(lane,grant!)).toBe(Boolean(result?.occupies));
 };
 const immediate=await tryHoldHostCapacityV1({...base,request:lent},check);
 expect(immediate.admit).toBe(true);
 if(immediate.admit)await immediate.finished;
 await withHostCapacityV1({...base,request:lent},check);
});
const parent=newHostCapacityIdV1();
const cases:Array<[string,object]>=[
 ["a normal grant",{request:request({})}],
 ["a unit growth of a parent grant",{request:request({operation:"cargo-growth",label:hostGrowthLabelV1(parent)})}],
 ["the supplementary reservation of a component pass inside a parent grant",{request:request({operation:"cargo-growth",label:hostGrowthLabelV1(parent),fixedMegabytes:759,priority:"interactive"})}],
 ["a labelled grant",{request:request({label:"component:energy"})}]
];
for(const [name,over] of cases)test(`${name}: the row on disk is a Grant, its measurements are a GrantStats sidecar and status reads it`,async()=>{
 const directory=fresh();
 await withHostCapacityV1(options(directory,over),async handle=>{
  const row=join(directory,"grants",`${handle.id}.json`);
  await sleep(policy.wait.heartbeatMilliseconds*8);
  const value=read(row);
  expect(isHostCapacityV1("Grant",value),JSON.stringify(value)).toBe(true);
  for(const key of ["peakMegabytes","observations","deviationMegabytes","riseMegabytes"])expect(value).not.toHaveProperty(key);
  const format=read(join(directory,"grants",`${handle.id}.format`));
  expect(isHostCapacityV1("GrantFormat",format)).toBe(true);
  expect(format.format).toBe(schema.definitions.Protocol.const.grantFormat);
  const stats=join(directory,"grants",`${handle.id}.stats`);
  expect(existsSync(stats)).toBe(true);
  expect(isHostCapacityV1("GrantStats",read(stats))).toBe(true);
  const status=await readHostCapacityStatusV1({directory,policy,control,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})});
  expect(status.grants.map(grant=>grant.id)).toContain(handle.id);
  expect(status.grants.find(grant=>grant.id===handle.id)!.foreign).toBeUndefined();
 });
 expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")||name.endsWith(".format"))).toEqual([]);
});

test("an admitted grant carries its decision trace: the reason and rule of the decision with the sample it saw, so the admission can be replayed",async()=>{
 const directory=fresh();
 await withHostCapacityV1(options(directory,{request:request({})}),async handle=>{
  const value=read(join(directory,"grants",`${handle.id}.json`));
  expect(isHostCapacityV1("Grant",value),JSON.stringify(value)).toBe(true);
  expect(value.admission).toEqual({reason:"fits",rule:"room",availableMegabytes:host.availableMegabytes,spareMegabytes:expect.any(Number),ahead:0});
  expect((value.admission as {spareMegabytes:number}).spareMegabytes).toBeGreaterThan(0);
 });
});

test("a request whose hard minimum exceeds what the host could ever give is refused with the typed refusal and its measured numbers",async()=>{
 const directory=fresh(),small={...host,totalMegabytes:3000,availableMegabytes:2500},wanted=request({operation:"graph-plan",fixedMegabytes:20000,minimumMegabytes:20000});
 const refused=await withHostCapacityV1(options(directory,{request:wanted,sample:async()=>({host:{...small,atMs:Date.now()},swappedOutMegabytes:0})}),async()=>"ran").then(()=>undefined,error=>error as unknown);
 expect(refused).toBeInstanceOf(HostCapacityRefusedV1);
 const typed=refused as HostCapacityRefusedV1;
 expect(["memoryNeverFits","memoryUnreachable","growthExceedsHost"]).toContain(typed.refusal);
 expect(typed.values.operation).toBe("graph-plan");
 expect(typed.values.total).toBe(3000);
 expect(typeof typed.values.floor).toBe("number");
 expect(Number(typed.values.floor)).toBeLessThanOrEqual(3000);
 expect(typed.texts.en.length).toBeGreaterThan(0);
},20000);

test("a request beyond the reach of the host is reshaped to the reach, waits for memory, reports the passed wait deadline and ends when it is cancelled",async()=>{
 const directory=fresh(),small={...host,totalMegabytes:8192,availableMegabytes:4000},wanted=request({operation:"graph-plan",fixedMegabytes:20000,minimumMegabytes:20000}),lines:string[]=[],abort=new AbortController(),bounded=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...policy.wait,deadlineBatchMilliseconds:1000}});
 const waiting=withHostCapacityV1(options(directory,{request:wanted,policy:bounded,write:(line:string)=>{lines.push(line);},control:{...control,signal:abort.signal},sample:async()=>({host:{...small,atMs:Date.now()},swappedOutMegabytes:0})}),async()=>"ran").then(()=>undefined,error=>error as unknown);
 const started=Date.now();
 while(lines.filter(line=>line.includes("waiting")).length<2&&Date.now()-started<15000)await sleep(20);
 const waits=lines.filter(line=>line.includes("waiting"));
 expect(waits.length).toBeGreaterThanOrEqual(2);
 expect(waits[0]).toContain("not enough free memory");
 expect(waits[0]).toContain(`need ${hostShapeLimitMegabytesV1(policy,small)} MB`);
 expect(waits[0]).not.toContain("20000");
 expect(waits.slice(1).join("\n")).toMatch(/past the wait limit of 1s/u);
 expect(lines.some(line=>line.startsWith("[capacity] admitted"))).toBe(false);
 abort.abort();
 const refused=await Promise.race([waiting,sleep(10000).then(()=>"hung")]);
 expect(refused).not.toBe("hung");
 expect(refused).toBeDefined();
 expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toEqual([]);
},30000);

test("a graph plan that asks to grow beyond what the host could ever give is refused with the typed growth refusal and its numbers instead of waiting for ever",async()=>{
 const directory=fresh(),plan=request({operation:"graph-plan",fixedMegabytes:3000,minimumMegabytes:3000}),total=host.totalMegabytes;
 const refused=await withHostCapacityV1(options(directory,{request:plan,observe:async()=>1500,sample:async()=>({host:{...host,unmanagedMegabytes:8400,atMs:Date.now()},swappedOutMegabytes:0})}),async handle=>{
  await sleep(policy.wait.heartbeatMilliseconds*8);
  return handle.grow!({megabytes:25000,minimumMegabytes:25000}).then(()=>undefined,error=>error as unknown);
 });
 expect(refused).toBeInstanceOf(HostCapacityRefusedV1);
 const typed=refused as HostCapacityRefusedV1;
 expect(typed.refusal).toBe("growthExceedsHost");
 expect(typed.values.operation).toBe("graph-plan");
 expect(typed.values.wanted).toBe(28000);expect(typed.values.unmanaged).toBe(8400);
 expect(Number(typed.values.reach)).toBeGreaterThan(0);expect(Number(typed.values.reach)).toBeLessThan(Number(typed.values.wanted));
 expect(typed.values.total).toBe(total);
 expect(typeof typed.values.floor).toBe("number");expect(typeof typed.values.unmanaged).toBe("number");
 expect(typed.texts.en).toContain(String(typed.values.reach));
});
