import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1(decisionFixture.policy),NOW=1_800_000_000_000;
const host=(total:number,available:number,grants:readonly HostGrantV1[]):HostSampleV1=>withUnmanagedHostV1({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:null,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as HostSampleV1,grants);
const grant=(megabytes:number,index:number,priority:"interactive"|"lent"="interactive"):HostGrantV1=>({id:`${priority}-grant-${index}`,operation:priority==="lent"?"remote-execution":"build",jobs:1,cpu:0,reservedMegabytes:megabytes,admittedAtMs:NOW-3_600_000,observedMegabytes:megabytes,priority,pid:100,startMs:1+index,bootAtMs:0});
const waiter=(id:string,priority:"batch"|"lent",megabytes:number,at:number):HostWaiterV1=>({request:{id,operation:priority==="lent"?"remote-execution":"test",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:NOW-10_000+at,pid:1,startMs:1});
const outcome=(row:{verdict:string;reason:string}):string=>row.verdict==="admit"?"admit":row.reason;

test("A lent request is admitted when it fits now and stays within what the drained host leaves after the head of the waiting local requests and the lent units that run; a local request that cannot fit even drained holds nothing back: every case equals the Python oracle",()=>{
 const counts=new Map<string,number>();
 for(const row of fixture.cases){
  const ledger=[...row.grants.map((megabytes,index)=>grant(megabytes,index)),...row.running.map((megabytes,index)=>grant(megabytes,index,"lent"))],queue=[...row.locals.map((megabytes,index)=>waiter(`local-${index}`,"batch",megabytes,index)),...row.lents.map((megabytes,index)=>waiter(`lent-${index}`,"lent",megabytes,100+index))];
  const decisions=evaluateHostCapacityV1(policy,host(row.totalMegabytes,row.availableMegabytes,ledger),ledger,queue,NOW).decisions;
  const answer=(id:string)=>decisions.find(each=>each.id===id)!;
  expect(row.locals.map((_,index)=>outcome(answer(`local-${index}`))),JSON.stringify(row)).toEqual(row.local);
  const lent=row.lents.map((_,index)=>outcome(answer(`lent-${index}`)));
  expect(lent,JSON.stringify(row)).toEqual(row.lent);
  for(const each of lent)counts.set(each,(counts.get(each)??0)+1);
 }
 for(const needed of ["admit","queue-order","memory"])expect(counts.get(needed)??0,`vectors reach ${needed}`).toBeGreaterThan(50);
});

test("A local request that can never fit this host does not hold back the lent class, one that waits for memory holds back exactly the memory it needs once the host is drained",()=>{
 const ledger=[grant(3000,0)],sample=host(16384,9000,ledger);
 const lent=(locals:readonly number[],megabytes:number)=>{
  const queue=[...locals.map((each,index)=>waiter(`local-${index}`,"batch",each,index)),waiter("lent","lent",megabytes,100)];
  return evaluateHostCapacityV1(policy,sample,ledger,queue,NOW).decisions.find(each=>each.id==="lent")!;
 };
 expect(lent([],2048)).toMatchObject({verdict:"admit"});
 expect(lent([20000],2048),"20000 MB never fits a 16 GB host").toMatchObject({verdict:"admit"});
 expect(lent([9000],2048),"9000 MB exceed the 7904 MB the drained host leaves: it holds all of them back").toMatchObject({verdict:"wait",reason:"queue-order"});
 expect(lent([5000],2048),"5000 MB waits now (4904 free) and needs 5000 of 7904: 2904 stay for lending").toMatchObject({verdict:"admit"});
 expect(lent([6000],2048),"6000 MB needs 6000 of 7904: only 1904 stay, 2048 would delay it").toMatchObject({verdict:"wait",reason:"queue-order"});
 expect(lent([6000],1536),"a unit within the remaining 1904 MB still runs ahead").toMatchObject({verdict:"admit"});
 expect(lent([6000,3000,3000,3000],1536),"the requests behind the head run after it: they hold back nothing of their own").toMatchObject({verdict:"admit"});
 expect(lent([6000,3000,3000,3000],2048),"the head keeps its 6000 MB however long the line is").toMatchObject({verdict:"wait",reason:"queue-order"});
});
