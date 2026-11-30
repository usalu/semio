import {expect,test} from "bun:test";
import {REMOTE_EXECUTION_NEED_POLICY_V1 as R,remoteExecutionNeedMegabytesV1} from "../nd/🟦️.ts";
import {placementChargeMegabytesV1,planDispatchV1,type PlacementOperationV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/⚖️placement/🟦️.ts";
import fixture from "./🔣️.json";

type Case=(typeof fixture.cases)[number];
type Placed=Readonly<{file:string;worker:string;need:number}>;

const entryOf=(origin:string,available:number):RemoteExecutionLoadEntryV1=>({report:{version:1,origin,platform:{key:"k",os:"macos",arch:"arm64",toolchain:"t",target:"x"},capacity:{cores:fixture.cores,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:0,load:0,headroom:false,need:{admits:true,availableMegabytes:available,floorMegabytes:fixture.floorMegabytes,swapOutMegabytesPerSecond:0,warden:null,background:[]},wallMs:0,worker:{state:"idle",concurrency:fixture.concurrency,running:0,sandbox:"darwin-sandbox",confinement:"full",network:"denied"},counters:{}} as never,receivedAtMs:0,offloadedIn:0,offloadedOut:0,refused:0});

function run(row:Case,flat:boolean):Readonly<{placed:readonly Placed[];waiting:readonly string[]}>{
 const entries=new Map(row.workers.map(worker=>[worker.name,entryOf(worker.name,worker.available)])),running=new Map(row.workers.map(worker=>[worker.name,0])),committed=new Map(row.workers.map(worker=>[worker.name,0]));
 let queue=row.files.map(file=>({file:file.path,need:flat?remoteExecutionNeedMegabytesV1("test-file"):remoteExecutionNeedMegabytesV1("test-file",file.declared??undefined)}));
 const placed:Placed[]=[];
 for(;;){
  const workers:PlacementWorkerV1[]=row.workers.map(worker=>({id:worker.name,name:worker.name,origin:worker.name,properties:[],concurrency:fixture.concurrency,running:running.get(worker.name)!,waiting:true,draining:false,refusedUntilMs:0,committedMegabytes:committed.get(worker.name)!}));
  const operations:PlacementOperationV1[]=queue.map(item=>({id:item.file,platform:[],tried:new Set<string>(),requester:undefined,peakMegabytes:item.need,needClass:"test-file"})),plan=planDispatchV1(operations,workers,{get:origin=>entries.get(origin)},0);
  if(plan.length===0)break;
  for(const step of plan){
   const item=queue.find(row=>row.file===step.operation)!;
   running.set(step.worker,running.get(step.worker)!+1);
   committed.set(step.worker,committed.get(step.worker)!+placementChargeMegabytesV1({declaredMegabytes:item.need,startedAtMs:0,...flat?{}:{startingBasisPoints:R.charge.startingBasisPoints}},undefined,120000));
   placed.push({file:item.file,worker:step.worker,need:item.need});
  }
  queue=queue.filter(item=>!plan.some(step=>step.operation===item.file));
 }
 return {placed,waiting:queue.map(item=>item.file)};
}

test("the rules of the fixture are the rules of the schema",()=>{expect(fixture.rules).toEqual(JSON.parse(JSON.stringify(R)));});

test("a batch of test files is spread over the ready machines exactly as the independent Python oracle says, with the per-file need and the flat class charge",()=>{
 expect(fixture.cases.length).toBeGreaterThanOrEqual(8);
 for(const row of fixture.cases){
  expect({name:row.name,...run(row,false)}).toEqual({name:row.name,...row.perFile});
  expect({name:row.name,...run(row,true)}).toEqual({name:row.name,...row.flat});
 }
});

test("the per-file need places more files than the flat class charge where the machines have little room, and never fewer",()=>{
 let gained=0;
 for(const row of fixture.cases){
  const better=run(row,false).placed.length,flat=run(row,true).placed.length;
  expect(better,row.name).toBeGreaterThanOrEqual(flat);
  gained+=better-flat;
 }
 expect(gained).toBeGreaterThan(0);
});

test("no machine is given a file it has no physical room for, and no machine more files than it has slots",()=>{
 for(const row of fixture.cases){
  const placed=run(row,false).placed,available=new Map(row.workers.map(worker=>[worker.name,worker.available]));
  for(const name of available.keys()){
   const mine=placed.filter(item=>item.worker===name);
   expect(mine.length,row.name).toBeLessThanOrEqual(fixture.concurrency);
   const charged=mine.reduce((sum,item)=>sum+Math.ceil(item.need*R.charge.startingBasisPoints/10000),0);
   expect(charged,row.name).toBeLessThanOrEqual(Math.max(0,available.get(name)!-fixture.floorMegabytes));
  }
 }
});

test("a gate action is charged its share of the need before its first heartbeat, then what it has not grown into, then nothing once the machine reports it",()=>{
 const base={declaredMegabytes:1400,startedAtMs:1000,startingBasisPoints:R.charge.startingBasisPoints};
 expect(placementChargeMegabytesV1(base,undefined,120000)).toBe(840);
 expect(placementChargeMegabytesV1({...base,measuredMegabytes:600},undefined,120000)).toBe(800);
 expect(placementChargeMegabytesV1({...base,measuredMegabytes:1500},undefined,120000)).toBe(0);
 expect(placementChargeMegabytesV1(base,1000+120000,120000)).toBe(0);
 expect(placementChargeMegabytesV1(base,1000+119999,120000)).toBe(840);
 expect(placementChargeMegabytesV1({declaredMegabytes:1400,startedAtMs:1000},undefined,120000),"a unit that is no gate keeps the whole peak").toBe(1400);
});

// proof build 1795987649.0944362: a result is never reused for another build of the siblings this file reads
