import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1000000000;
const g=(id:string,operation:string,mb:number,age:number,pid:number,extra:object={}):HostGrantV1=>({id,operation,jobs:1,cpu:1,reservedMegabytes:mb,admittedAtMs:now-age*1000,observedMegabytes:mb,pid,startMs:1,bootAtMs:0,...extra} as HostGrantV1);

const ledger0=[g("build","run",1119,7000,77479,{session:"s1"}),g("maint","maintenance",918,200,55503,{session:"d"}),g("test","test-file",1858,100,832,{session:"d"})];
const mk=(avail:number,ledger:HostGrantV1[])=>withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:avail,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytes:0,swapOutMegabytesPerSecond:0,load:3,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as never,ledger);
const w=(id:string,operation:string,priority:string,mb:number,wait:number,pid:number,extra:object={},top:object={}):HostWaiterV1=>({request:{id,operation,priority:priority as never,minimumJobs:1,preferredJobs:1,fixedMegabytes:mb,perJobMegabytes:0,cpuPerJob:1,...extra},arrivedAtMs:now-wait*1000,pid,startMs:1,session:pid===1?"a":"s1",...top} as HostWaiterV1);
const run=(name:string,ledger:HostGrantV1[],q:HostWaiterV1[],avail=6500)=>console.log(name,JSON.stringify(evaluateHostCapacityV1(policy,mk(avail,ledger),ledger,q,now).decisions.map(d=>[d.id,d.verdict,d.reason])));
const svc=(extra:object={},top:object={})=>w("svc","interactive-service","interactive",1536,2000,2,{retainReservation:true,...extra},top);


const held=g("svc","interactive-service",1536,3000,2,{retainReservation:true,observedMegabytes:253,rebuildScope:"s",servingSinceMs:now-2000000,lowSinceMs:now-2000000,childlessSinceMs:now-2000000});


const sv=svc({},{upgrade:true,rebuild:"s"});


const sv2=(wait:number,extra:object={})=>w("svc","interactive-service","interactive",1536,wait,2,{retainReservation:true,minimumMegabytes:1536,...extra},{upgrade:true,rebuild:"s"});
for(const wait of [40,120,250])for(const avail of [5750,6500]){
 const q=[w("wgpu","command","top",2048,wait,1),sv2(5)];
 const e=evaluateHostCapacityV1(policy,mk(avail,[...ledger0,held]),[...ledger0,held],q,now);console.log(wait,avail,JSON.stringify(e.decisions.map(d=>[d.id,d.verdict,d.reason,(d as any).trace?.rule])));}
