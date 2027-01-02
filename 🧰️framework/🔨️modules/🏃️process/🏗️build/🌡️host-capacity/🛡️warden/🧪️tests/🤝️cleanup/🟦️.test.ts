import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createWardenOfferV1} from "../../🤝️handover/🟦️.ts";
import {runHostWardenLoopV1,type HostWardenPortsV1} from "../../🔁️loop/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenHostV1} from "../../🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";
import {exerciseDiskHandover} from "./disk.ts";
import diskCases from "./disk.json" with {type:"json"};
import wakeCases from "./arm-wake.json" with {type:"json"};

const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:9000,swapUsedMegabytes:500,swapOutMegabytesPerSecond:0,compressedMegabytes:1000,pressure:"normal",swapFreeMegabytes:2500,swapVolumeFreeMegabytes:35000};
const code="0123456789abcdef",policy={...HOST_WARDEN_POLICY_V1,codeCheckMilliseconds:1,idleMilliseconds:60000},tables={roots:["^/never"],never:[],kinds:[]};
const portsOf=(directory:string):HostWardenPortsV1=>({directory,now:Date.now,write:()=>{},mode:()=>"enforce",sample:async()=>host,table:async()=>[],signal:()=>{throw Error("unexpected signal");},sleep:async()=>{await Bun.sleep(2);}});

for(const {name,change,...expected} of diskCases)test(name,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"warden-disk-handover-"));
 try{expect(await exerciseDiskHandover(directory,change as Parameters<typeof exerciseDiskHandover>[1]))
  .toEqual({...expected,owned:true,aborted:true,releases:1});}
 finally{rmSync(directory,{recursive:true,force:true});}
});

test("the incumbent keeps sampling and owning its lock while arming goes unanswered",async()=>{
 const root=mkdtempSync(join(tmpdir(),"warden-unarmed-")),directory=join(root,"warden"),lock=join(directory,"lock.json");
 mkdirSync(directory);
 let samplesAfterArm=0,sent=false,detached=false;
 const ports={...portsOf(directory),sample:async()=>{
  if(sent){expect(JSON.parse(readFileSync(lock,"utf8")).pid).toBe(process.pid);samplesAfterArm++;}
  return host;
 }};
 const watermark={tick:()=>{},busy:()=>false,stop:async(options?:{detach?:boolean})=>{if(options?.detach)detached=true;}};
 try{
  const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy,tables,watermark,code:"0000000000000000",sources:()=>code,maxTicks:5,successor:(owner,wanted,deadline)=>{
   const offer=createWardenOfferV1({pid:20,live:()=>true,send:(_message,done)=>{sent=true;done(null);},disconnect:()=>{}},owner,wanted,deadline);
   offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted});
   return offer;
  }});
  expect(result.reason).toBe("limit");
  expect(samplesAfterArm).toBeGreaterThan(0);
  expect(detached).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("release follows an exact armed receipt and cleanup",async()=>{
 const directory=join(mkdtempSync(join(tmpdir(),"warden-release-")),"warden");mkdirSync(directory);let detached=false,sent=false;
 const watermark={tick:()=>{},busy:()=>false,stop:async(options?:{detach?:boolean})=>{if(options?.detach)detached=true;}};
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:portsOf(directory),policy,tables,watermark,code:"0000000000000000",sources:()=>code,maxTicks:8,successor:(owner,wanted,deadline)=>{
  const offer=createWardenOfferV1({pid:20,live:()=>true,send:(message,done)=>{expect(detached).toBe(false);sent=true;done(null);offer.receive({...message as object,kind:"warden-armed-v1"});},disconnect:()=>{}},owner,wanted,deadline);offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted});return offer;
 }});
 expect(result.reason).toBe("code");expect(sent).toBe(true);expect(detached).toBe(true);
});

test("the original holder retains its lock when the successor disappears after the IPC send",async()=>{
 const root=mkdtempSync(join(tmpdir(),"warden-release-loss-")),directory=join(root,"warden"),lock=join(directory,"lock.json");mkdirSync(directory);
 let sent=false,alive=true,laterSamples=0;
 const ports={...portsOf(directory),sample:async()=>{if(sent){expect(JSON.parse(readFileSync(lock,"utf8")).pid).toBe(process.pid);laterSamples++;}return host;}};
 try{
  const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy,tables,code:"0000000000000000",maxTicks:5,sources:()=>{if(sent)alive=false;return code;},successor:(owner,wanted,deadline)=>{
   const offer=createWardenOfferV1({pid:20,live:()=>alive,send:(_message,done)=>{sent=true;done(null);},disconnect:()=>{}},owner,wanted,deadline);
   offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted});return offer;
  }});
  expect(result.reason).toBe("limit");expect(sent).toBe(true);expect(laterSamples).toBeGreaterThan(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

for(const row of wakeCases)test(row.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"warden-arm-wake-")),directory=join(root,"warden");
 mkdirSync(directory);
 try{
  const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; print(json.dumps(sqlite3.connect(':memory:').execute('select ?=1, case when ? then 0 else 1 end',[int(sys.argv[1])]*2).fetchone()))",row.armed?"1":"0"],{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual([Number(row.release),row.samplesAfterArm]);
  let now=1000,samplesAfterArm=0;
  let reply:(()=>void)|undefined;
  const ports:HostWardenPortsV1={...portsOf(directory),now:()=>now,sample:async()=>{if(reply!==undefined)samplesAfterArm++;return host;},sleep:async(_ms,signal)=>{
   if(reply===undefined){now++;return;}
   if(row.armed)reply();
   if(signal?.aborted!==true)now+=100;
  }};
  const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:0,handoverWaitMilliseconds:30},tables,code:"0000000000000000",sources:()=>code,maxTicks:3,successor:(owner,wanted,deadline)=>{
   const offer=createWardenOfferV1({pid:20,live:()=>true,send:(message,done)=>{reply=()=>{if(offer.state()==="sending")offer.receive({...message as object,kind:"warden-armed-v1"},now);};done(null);},disconnect:()=>{}},owner,wanted,deadline);
   offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted},now);
   return offer;
  }});
  expect(result.reason==="code").toBe(row.release);
  expect(samplesAfterArm).toBe(row.samplesAfterArm);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an armed reply wakes the guard once: while its lock cannot be read it keeps its pace",async()=>{
 const root=mkdtempSync(join(tmpdir(),"warden-wake-once-")),directory=join(root,"warden"),lock=join(directory,"lock.json");mkdirSync(directory);
 let now=1000,sent=false,owned="";const sleeps:boolean[]=[];
 const ports:HostWardenPortsV1={...portsOf(directory),now:()=>now,sleep:async(_ms,signal)=>{now+=5;if(sent)sleeps.push(signal?.aborted===true);if(sleeps.length===6)writeFileSync(lock,owned);}};
 try{
  const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:0},tables,code:"0000000000000000",sources:()=>code,maxTicks:20,successor:(owner,wanted,deadline)=>{
   const offer=createWardenOfferV1({pid:20,live:()=>true,send:(message,done)=>{owned=readFileSync(lock,"utf8");rmSync(lock);sent=true;done(null);offer.receive({...message as object,kind:"warden-armed-v1"},now);},disconnect:()=>{}},owner,wanted,deadline);
   offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted},now);return offer;
  }});
  expect(sleeps.filter(Boolean)).toHaveLength(1);
  expect(sleeps.length).toBe(6);
  expect(result.reason).toBe("code");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the lock falls only after the disk controller has stopped, so no successor sweeps beside it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"warden-disk-order-")),directory=join(root,"warden"),lock=join(directory,"lock.json");mkdirSync(directory);
 const events:string[]=[],note=(text:string)=>events.push(`${text}, lock ${existsSync(lock)?"held":"gone"}`);let beside:ReturnType<typeof claim>|undefined;
 const claim=()=>runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:portsOf(directory),policy,tables,code,sources:()=>code,maxTicks:1,createWatermark:async()=>{note("next starts");return {tick:()=>{},busy:()=>false,stop:async()=>{}};}});
 try{
  const first=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:portsOf(directory),policy,tables,watermark:{tick:()=>{},busy:()=>false,stop:async()=>{note("first stops");beside=claim();await Bun.sleep(40);note("first stopped");}},code:"0000000000000000",sources:()=>code,maxTicks:8,successor:(owner,wanted,deadline)=>{
   const offer=createWardenOfferV1({pid:20,live:()=>true,send:(message,done)=>{done(null);offer.receive({...message as object,kind:"warden-armed-v1"});},disconnect:()=>{}},owner,wanted,deadline);offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted});return offer;
  }});
  expect(first.reason).toBe("code");
  expect((await beside)?.reason).toBe("locked");
  expect(existsSync(lock)).toBe(false);
  expect((await claim()).reason).toBe("limit");
  expect(events).toEqual(["first stops, lock held","first stopped, lock held","next starts, lock held"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
