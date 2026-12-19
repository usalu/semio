/** 🚪️ Contract: the gate takes speculative grants back for a waiting interactive request: a memory shortage cancels the youngest speculative grant through the preempt marker with a notice in both languages (its body is told through `preempted`, the request is admitted), a core shortage pauses a grant that declared itself pausable (SIGSTOP of its tree, SIGCONT once the request ran), never touches a batch grant, and a service that finished its build is charged what it holds and takes its memory back fairly before a rebuild.
 * @see ../🟦️.ts
 * @see ../../../🧗️ladder/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readGrants} from "../../../🎫️gate/📖️status/🟦️.ts";
import {isHostCapacityV1,hostGrantControlPathV1,hostPreemptPathV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostRequestV1,type HostSampleV1} from "../../../🟦️.ts";
import base from "../../🧫️fixtures/🔣️.json";
import schema from "../../../🧬️schema/🔣️.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(realpathSync(tmpdir()),"ladder-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...base.policy,memory:{...base.policy.memory,serving:{afterMilliseconds:0,keepMegabytes:256,keepBasisPoints:15000}},wait:{...base.policy.wait,pollMilliseconds:10,progressMilliseconds:50,bypassMilliseconds:100,deadlockMilliseconds:100000,unreachableMilliseconds:100000,sampleMaximumAgeMilliseconds:0,classPreempt:{afterMilliseconds:100,pauseMaximumMilliseconds:5000,victimLimit:4}}} as never);
const host=(availableMegabytes:number,load=0):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:2,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load,openFiles:8000,openFilesMaximum:245760,attachedImages:null}) as never;
const control=(signal=new AbortController().signal)=>({signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(fixedMegabytes:number,more:object={}):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes,perJobMegabytes:0,cpuPerJob:1,...more}) as HostRequestV1;
const ports=(directory:string,sample:()=>HostSampleV1,lines:string[],language="en_US.UTF-8",more:object={})=>({directory,policy,environment:{LANG:language},write:(line:string)=>{lines.push(line);if(process.env.LADDER_TRACE)console.log(line);},observe:async()=>null,sample:async()=>({host:sample(),swappedOutMegabytes:0}),...more});
const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

test("an interactive request that waits for memory cancels the speculative grant with a notice in both languages, never the batch grant, and runs",async()=>{
 for(const [language,words] of [["en_US.UTF-8",["cancelling","was cancelled"]],["de_DE.UTF-8",["abgebrochen","abgebrochen"]]] as const){
  const directory=fresh(),lines:string[]=[];let available=9000;const preempted:string[]=[];
  const speculative=withHostCapacityV1({...ports(directory,()=>host(available),lines,language),request:request(3000,{priority:"speculative",label:"spec-build"}),control:control()},async handle=>{
   await new Promise<void>(done=>{handle.preempted!.addEventListener("abort",()=>{preempted.push("spec");available=9000;done();},{once:true});});
   return handle.id;
  });
  await sleep(50);
  const batch=withHostCapacityV1({...ports(directory,()=>host(available),lines,language),request:request(500,{label:"batch-job"}),control:control()},async handle=>{await sleep(1500);return handle.id;});
  await sleep(50);
  available=5000;
  const interactive=await withHostCapacityV1({...ports(directory,()=>host(available),lines,language),request:request(2500,{priority:"interactive",minimumMegabytes:2500,label:"dev-server"}),control:control()},async handle=>handle.reservedMegabytes);
  expect(interactive).toBe(2500);
  expect(preempted).toEqual(["spec"]);
  const joined=lines.join("\n");
  expect(joined).toContain(words[0]);expect(joined).toContain(words[1]);expect(joined).toContain("spec-build");
  expect(joined).not.toContain("batch-job (cancel");
  const id=await speculative;expect(existsSync(hostPreemptPathV1(directory,id))).toBe(false);
  await batch;
 }
},60000);

test("an interactive request that waits for a core pauses the pausable speculative grant (SIGSTOP of its tree) and the grant continues (SIGCONT) once the request ran",async()=>{
 const directory=fresh(),lines:string[]=[],signals:string[]=[];let load=0;
 const child=424242,tree=(pid:number)=>new Map<number,readonly number[]>([[pid,[child]]]);
 const rows=[{pid:process.ppid,parent:1,group:process.ppid,start:500,uid:0},{pid:process.pid,parent:process.ppid,group:process.pid,start:1000,uid:0},{pid:child,parent:process.pid,group:child,start:2000,uid:0}];
 const guard={table:()=>rows,self:()=>({pid:process.pid,uid:0,ancestors:[process.ppid]}),send:(pid:number,name:string)=>{signals.push(`${name}:${pid}`);},journal:()=>undefined,report:()=>undefined};
 const speculative=withHostCapacityV1({...ports(directory,()=>host(12000,load),lines,"en_US.UTF-8",{tree,guard}),request:request(1000,{priority:"speculative",pausable:true,cpuPerJob:4,label:"spec-warm"}),control:control()},async handle=>{
  const started=Date.now();
  while(!signals.includes(`SIGCONT:${child}`)&&Date.now()-started<8000)await sleep(20);
  return handle.id;
 });
 await sleep(60);
 await withHostCapacityV1({...ports(directory,()=>host(12000,load),lines),request:request(500,{priority:"interactive",label:"acceptance-run"}),control:control()},async handle=>handle.id);
 await speculative;
 expect(signals).toEqual([`SIGSTOP:${child}`,`SIGCONT:${child}`]);
 const joined=lines.join("\n");
 expect(joined).toContain("pausing spec-warm");expect(joined).toContain("is paused (SIGSTOP)");expect(joined).toContain("continues (SIGCONT)");
},60000);

test("a service that finished its build is charged what it holds, a rebuild takes the memory back fairly and ends the serving charge",async()=>{
 const directory=fresh(),lines:string[]=[];
 await withHostCapacityV1({...ports(directory,()=>host(12000),lines),observe:async()=>600,request:request(4096,{operation:"interactive-service",priority:"interactive",retainReservation:true,label:"dev"}),control:control()},async handle=>{
  expect(handle.serve).toBeDefined();
  const row=()=>readGrants(directory,Date.now(),policy,undefined,new AbortController().signal,false).find(grant=>grant.id===handle.id)!;
  expect(row().servingSinceMs).toBeUndefined();
  expect(await handle.serve!()).toBe(true);
  expect(row().servingSinceMs).toBeGreaterThan(0);
  expect(await handle.serve!()).toBe(false);
  expect(await handle.rebuild!()).toBe(true);
  expect(row().servingSinceMs).toBeUndefined();
  expect(await handle.rebuild!()).toBe(false);
 });
},60000);

test("the row of a speculative pausable grant keeps the grant format and priority an older process reads; the ladder lives beside it",async()=>{
 const directory=fresh(),lines:string[]=[];
 await withHostCapacityV1({...ports(directory,()=>host(12000),lines),request:request(1000,{priority:"speculative",pausable:true,label:"spec-warm"}),control:control()},async handle=>{
  const folder=join(directory,"grants"),read=(name:string)=>JSON.parse(readFileSync(join(folder,name),"utf8"));
  const row=read(`${handle.id}.json`);
  expect(isHostCapacityV1("Grant",row)).toBe(true);
  expect(row.priority).toBe("batch");
  expect(row.pausable).toBeUndefined();
  expect(read(`${handle.id}.format`)).toEqual({format:schema.definitions.Protocol.const.grantFormat});
  expect(read(`${handle.id}.ladder`)).toEqual({priority:"speculative",pausable:true});
  expect(isHostCapacityV1("GrantLadder",read(`${handle.id}.ladder`))).toBe(true);
  const seen=readGrants(directory,Date.now(),policy,undefined,new AbortController().signal,false).find(grant=>grant.id===handle.id)!;
  expect(seen.priority).toBe("speculative");expect(seen.pausable).toBe(true);
 });
},60000);

test("a process of the grant asks its holder through the markers: serve books the serving charge, rebuild takes the memory back and the marker is gone when it is done",async()=>{
 const directory=fresh(),lines:string[]=[];
 await withHostCapacityV1({...ports(directory,()=>host(12000),lines),observe:async()=>600,request:request(4096,{operation:"interactive-service",priority:"interactive",retainReservation:true,label:"dev"}),control:control()},async handle=>{
  const row=()=>readGrants(directory,Date.now(),policy,undefined,new AbortController().signal,false).find(grant=>grant.id===handle.id)!;
  const until=async(done:()=>boolean)=>{const started=Date.now();while(!done()&&Date.now()-started<8000)await sleep(20);return done();};
  writeFileSync(hostGrantControlPathV1(directory,handle.id,"serve"),"");
  expect(await until(()=>row().servingSinceMs!==undefined)).toBe(true);
  expect(existsSync(hostGrantControlPathV1(directory,handle.id,"serve"))).toBe(false);
  writeFileSync(hostGrantControlPathV1(directory,handle.id,"rebuild"),"");
  expect(await until(()=>row().servingSinceMs===undefined&&!existsSync(hostGrantControlPathV1(directory,handle.id,"rebuild")))).toBe(true);
 });
},60000);
