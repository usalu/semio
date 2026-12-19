import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostClassRuleV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,...fixture.policy}}),NOW=1_800_000_000_000;
const host=(total:number,available:number,grants:readonly HostGrantV1[]):HostSampleV1=>withUnmanagedHostV1({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:null,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as HostSampleV1,grants);
const grant=(megabytes:number,index:number):HostGrantV1=>({id:`grant-${index}`,operation:"build",jobs:1,cpu:0,reservedMegabytes:megabytes,admittedAtMs:NOW-3_600_000,observedMegabytes:megabytes,priority:"interactive",pid:100,startMs:1+index,bootAtMs:0});
const waiter=(id:string,priority:HostWaiterV1["request"]["priority"],megabytes:number,at:number):HostWaiterV1=>({request:{id,operation:priority==="lent"?"remote-execution":"test",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:NOW-10_000+at,pid:1,startMs:1});
const outcome=(row:{verdict:string;reason:string}):string=>row.verdict==="admit"?"admit":row.reason;

test("The class table of the schema says which waiting request holds back which class: the publication of the machine itself holds back no work of the fleet",()=>{
 const classes=schema.definitions.Protocol.const.classes as Record<string,{holdsBack:string[];raisesBarrier:boolean;headsLine:boolean}>;
 expect(hostClassRuleV1("background")).toEqual({holdsBack:["speculative"],raisesBarrier:false,headsLine:false});
 expect(hostClassRuleV1("batch").holdsBack).toEqual(["speculative","lent"]);
 expect(hostClassRuleV1("interactive").holdsBack).toContain("lent");
 expect(hostClassRuleV1("top").headsLine).toBe(true);
 expect(hostClassRuleV1("lent")).toEqual({holdsBack:[],raisesBarrier:true,headsLine:false});
 expect(hostClassRuleV1("unnamed")).toEqual({holdsBack:[],raisesBarrier:false,headsLine:false});
 expect(Object.keys(classes).sort()).toEqual(Object.keys(schema.definitions.Protocol.const.priorityOrder).filter(name=>name!=="agent").sort());
 for(const [name,row] of Object.entries(classes))for(const held of row.holdsBack)expect(schema.definitions.Protocol.const.priorityOrder[held as "lent"],`${name} holds back ${held}`).toBeGreaterThan(schema.definitions.Protocol.const.priorityOrder[name as "lent"]);
});

test("Every case equals the Python oracle: a waiting background request never refuses the lent class, a waiting batch or interactive request still does, and background holds back speculative work",()=>{
 const counts=new Map<string,number>();
 for(const row of fixture.cases){
  const ledger=row.grants.map(grant),locals=row.locals as [string,number][];
  const queue=[...locals.map(([name,megabytes],index)=>waiter(`local-${index}`,name as "batch",megabytes,index)),...row.lents.map((megabytes,index)=>waiter(`lent-${index}`,"lent",megabytes,100+index))];
  const decisions=evaluateHostCapacityV1(policy,host(row.totalMegabytes,row.availableMegabytes,ledger),ledger,queue,NOW).decisions;
  const answer=(id:string)=>outcome(decisions.find(each=>each.id===id)!);
  expect(locals.map((_,index)=>answer(`local-${index}`)),JSON.stringify(row)).toEqual(row.local);
  const lent=row.lents.map((_,index)=>answer(`lent-${index}`));
  expect(lent,JSON.stringify(row)).toEqual(row.lent);
  for(const each of lent)counts.set(each,(counts.get(each)??0)+1);
 }
 for(const needed of ["admit","queue-order","memory"])expect(counts.get(needed)??0,`vectors reach ${needed}`).toBeGreaterThan(50);
 const publications=fixture.cases.filter(row=>row.locals.length>0&&row.locals.every(([name])=>name==="background"||name==="speculative")&&row.locals.some(([name])=>name==="background"));
 expect(publications.length).toBeGreaterThan(200);
 for(const row of publications)expect(row.lent,JSON.stringify(row)).not.toContain("queue-order");
});

test("On a 16 GB mini a waiting 5120 MB publication refuses the lent class as batch and not as background, and a foreground publication keeps its precedence",()=>{
 const total=16384,available=7800,sample=host(total,available,[]);
 const lent=(priority:"batch"|"background"|"interactive")=>evaluateHostCapacityV1(policy,sample,[],[waiter("publication",priority,5120,0),waiter("lent","lent",256,100)],NOW).decisions;
 expect(outcome(lent("batch").find(row=>row.id==="lent")!)).toBe("queue-order");
 expect(outcome(lent("interactive").find(row=>row.id==="lent")!)).toBe("queue-order");
 expect(lent("background").find(row=>row.id==="lent")).toMatchObject({verdict:"admit"});
 expect(lent("background").find(row=>row.id==="publication")).toMatchObject({verdict:"wait",reason:"memory"});
 const idle=host(total,9000,[]);
 expect(evaluateHostCapacityV1(policy,idle,[],[waiter("publication","background",4500,0)],NOW).decisions[0]).toMatchObject({verdict:"admit"});
});

test("A waiting background request raises no barrier and heads no line: later local work of any class is not queued behind it",()=>{
 const sample=host(16384,7800,[]);
 const decisions=(priority:"background"|"batch")=>evaluateHostCapacityV1(policy,sample,[],[waiter("publication",priority,6000,0),waiter("small","interactive",512,5_000)],NOW).decisions.find(row=>row.id==="small")!;
 expect(decisions("background")).toMatchObject({verdict:"admit"});
 expect(decisions("batch")).toMatchObject({verdict:"admit"});
 const aged=(priority:"background"|"batch")=>evaluateHostCapacityV1(policy,sample,[],[{...waiter("publication",priority,5120,0),arrivedAtMs:NOW-400_000,request:{...waiter("publication",priority,5120,0).request,queuedSinceMs:NOW-400_000}},{...waiter("later","batch",1536,0),arrivedAtMs:NOW-1000}],NOW).decisions.find(row=>row.id==="later")!;
 expect(aged("background")).toMatchObject({verdict:"admit"});
});

test("the stored vectors are exactly what the independent Python oracle writes from the class table of the schema",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--check"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});
