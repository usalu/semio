import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createReadyLeaseV1,createReadyPortsV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1}from"../../../🟦️.ts";
import{PLAN_PRODUCER_POLICY_V1 as P}from"../../🟦️.ts";
import cases from"../../../🧮️plan-funding/🧪️tests/🔣️.json"with{type:"json"};
import{storeGateV1}from"../../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

/** 🔌️ Contract: a worker that waits for a plan it cannot fund leaves a want with the arguments of its stage and the grant it needs (and only then), the production ports write it into the group store and count the group server as a peer through its own memory row.
 * @see ../../🟦️.ts */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:["run-many","--projects=a","--targets=build"],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const ended=(exit:number,tail:string[]):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail});
const loop=async(tail:string[],plan:NonNullable<ReadyPortsV1["plan"]>,turns:number)=>{
 const lease=mkdtempSync(join(tmpdir(),"ready-pp-"));scratch.push(lease);
 const stages=[stage("workspace")],digest=readyDigestsV1({platform:"macos",hash:()=>"c".repeat(64),stages}),shared={state:emptyReadyStateV1() as ReadyLocalStateV1,marker:false,now:1_000_000},controller=new AbortController();let sleeps=0;
 const ports:ReadyPortsV1={server:false,stages,now:()=>shared.now,jitter:0,cores:4,sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(next=>setTimeout(next,2));if(++sleeps>=turns||signal.aborted)controller.abort();},digests:async()=>digest,state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},repoPresent:()=>true,human:()=>false,lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),plan,run:async()=>ended(1,tail),status:{update:()=>undefined},say:()=>undefined};
 await runReadyV1(ports,controller.signal);
};

test("a stage that waits for the fleet leaves a want with its arguments and the need, a stage that waits for memory or fails otherwise leaves none",async()=>{
 const wants:{neededMegabytes:number;arguments:readonly string[]}[]=[],peers=[{origin:"g1-server",ceilingMegabytes:8192,ready:true,ageMilliseconds:1000}];
 await loop([...cases.evidence[0]!.lines],{ceilingMegabytes:6553,self:"g1-m07",peers:()=>peers,want:row=>{wants.push(row);}},2);
 expect(wants[0]).toEqual({neededMegabytes:7242,arguments:["run-many","--projects=a","--targets=build"]});
 wants.length=0;
 await loop([...cases.evidence[0]!.lines],{ceilingMegabytes:8192,self:"g1-m05",peers:()=>[],want:row=>{wants.push(row);}},2);
 expect(wants,"the own ceiling carries 7242 MB: wait for memory, no want").toEqual([]);
 await loop(["error: something else"],{ceilingMegabytes:6553,self:"g1-m07",peers:()=>[],want:row=>{wants.push(row);}},2);
 expect(wants).toEqual([]);
 await loop([...cases.evidence[0]!.lines],{ceilingMegabytes:6553,self:"g1-m07",peers:()=>peers,want:()=>{throw Error("store gone");}},2);
});

test("the production ports write the want into the group store and read the group server as a peer",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-pp-store-"));scratch.push(store);await storeGateV1.settle(store);
 const origins=join(store,"v1","origins");
 for(const[origin,rows]of Object.entries({"g1-server":{"memory.json":{version:1,atMs:Date.now(),host:{totalMegabytes:32768}}},"g1-m01":{"memory.json":{version:1,atMs:Date.now(),host:{totalMegabytes:16384}},"ready.json":{ready:true,updatedMs:Date.now()}}})){mkdirSync(join(origins,origin),{recursive:true});for(const[name,value]of Object.entries(rows))writeFileSync(join(origins,origin,name),JSON.stringify(value));}
 const written:{file:string;text:string}[]=[],ports=await createReadyPortsV1({root:store,environment:{SEMIO_FLEET_STORE_ROOT:store},origin:"g1-m07",group:"g1",writer:{write:(file,text)=>{written.push({file,text});},flush:async()=>undefined,pending:()=>0},say:()=>undefined});
 expect(ports.plan!.peers().map(row=>[row.origin,row.ceilingMegabytes,row.ready]).sort()).toEqual([["g1-m01",6553,true],["g1-server",8192,true]]);
 ports.plan!.want!({neededMegabytes:7242,arguments:["run","a:build"]});
 expect(written.length).toBe(1);
 expect(written[0]!.file).toBe(join(origins,"g1-m07",P.wantedName));
 expect(JSON.parse(written[0]!.text)).toMatchObject({version:1,origin:"g1-m07",neededMegabytes:7242,arguments:["run","a:build"]});
 expect(readFileSync(join(origins,"g1-server","memory.json"),"utf8")).toContain("32768");
});
