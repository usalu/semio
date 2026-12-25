/** 🔭️ Contract: with the real `lsof` of the host (newer versions emit a file-set `f` line per open file next to the `p` and `c` lines that were asked for) a backing file held open by the own process is free, one held by another process is held and free again once that process ends, so the backing wait of an image resize never runs out its 120 s on a census it could not read (incident g1-m12-886).
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {closeSync,mkdtempSync,openSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createNativeImageBackingProbeV1,createNativeImageExecRunnerV1,waitNativeImageBackingFreeV1} from "../🟦️.ts";

test.skipIf(process.platform!=="darwin")("the system probe tells the own holder from a foreign one and the wait ends when the foreign holder ends",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-backing-held-")),image=join(directory,"fixed.dmg");writeFileSync(image,"x");
 const run=createNativeImageExecRunnerV1({timeout:30000,maxBuffer:1048576}),probe=createNativeImageBackingProbeV1({image,run});
 try{
  expect(await probe.held()).toBe(false);
  const own=openSync(image,"r");try{expect(await probe.held()).toBe(false);}finally{closeSync(own);}
  const child=spawn("/bin/sh",["-c","exec sleep 60 < \"$0\"",image],{stdio:"ignore"});
  try{
   for(let attempt=0;attempt<100&&!await probe.held();attempt++)await Bun.sleep(50);
   expect(await probe.held()).toBe(true);
   expect(probe.diagnostic()).toContain(`${child.pid} sleep`);
   let clock=0;const polls:number[]=[];
   const waiting=waitNativeImageBackingFreeV1({image,check:()=>{},port:{held:async()=>{polls.push(clock);return probe.held();},now:()=>clock,sleep:async milliseconds=>{clock+=milliseconds;if(clock>=1000)child.kill("SIGKILL");await Bun.sleep(milliseconds>5?20:0);}}});
   await expect(waiting).resolves.toBeUndefined();expect(polls.length).toBeGreaterThan(1);
  }finally{child.kill("SIGKILL");}
  for(let attempt=0;attempt<100&&await probe.held();attempt++)await Bun.sleep(50);
  expect(await probe.held()).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
