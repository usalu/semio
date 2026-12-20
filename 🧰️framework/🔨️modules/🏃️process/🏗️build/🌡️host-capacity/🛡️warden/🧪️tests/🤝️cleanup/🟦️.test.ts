import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createWardenOfferV1} from "../../🤝️handover/🟦️.ts";
import {runHostWardenLoopV1,type HostWardenPortsV1} from "../../🔁️loop/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenHostV1} from "../../🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";

const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:9000,swapUsedMegabytes:500,swapOutMegabytesPerSecond:0,compressedMegabytes:1000,pressure:"normal",swapFreeMegabytes:2500,swapVolumeFreeMegabytes:35000};
const code="0123456789abcdef",policy={...HOST_WARDEN_POLICY_V1,codeCheckMilliseconds:1,idleMilliseconds:60000},tables={roots:["^/never"],never:[],kinds:[]};
const portsOf=(directory:string):HostWardenPortsV1=>({directory,now:Date.now,write:()=>{},mode:()=>"enforce",sample:async()=>host,table:async()=>[],signal:()=>{throw Error("unexpected signal");},sleep:async()=>{await Bun.sleep(2);}});

test("a child dying during detached cleanup leaves disk recovery and the guard ticking",async()=>{
 const directory=join(mkdtempSync(join(tmpdir(),"warden-cleanup-")),"warden");mkdirSync(directory);let alive=true,detached=false,laterTicks=0,cancelled=false;
 const watermark={tick:()=>{if(detached)laterTicks++;},busy:()=>false,stop:async(options?:{detach?:boolean})=>{if(options?.detach){detached=true;alive=false;}}};
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports:portsOf(directory),policy,tables,watermark,code:"0000000000000000",sources:()=>code,maxTicks:5,successor:(owner,wanted,deadline)=>{
  const offer=createWardenOfferV1({pid:20,live:()=>alive,send:(message,done)=>{done(null);offer.receive({...message as object,kind:"warden-armed-v1"});},disconnect:()=>{cancelled=true;}},owner,wanted,deadline);offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code:wanted});return offer;
 }});
 expect(result.reason).toBe("limit");expect(detached).toBe(true);expect(cancelled).toBe(true);expect(laterTicks).toBeGreaterThan(0);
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
