/** 🫥️ Contract: while the service is idle between collections nothing keeps the store volume busy. The store keeps no handle, a collection takes `gc.lock` for itself only (open, collect, close, remove), so the volume detaches without force straight after a put, a read and a full collection, and a collection that runs meanwhile is the only thing that makes the detach wait. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {collectCasV1} from "../../../🧹️collector/🟦️.ts";
import {createCasStoreV1} from "../../../🗃️store/🟦️.ts";
import {casVolumeRunV1,ensureCasVolumeV1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const quiet=new AbortController();
const holders=(root:string):string=>spawnSync("lsof",["-n","-P","-w","+D",root],{encoding:"utf8"}).stdout.split("\n").slice(1).filter(Boolean).join("\n");

test.skipIf(process.platform!=="darwin")("after a put, a read and a collection the volume holds nobody and detaches without force",async()=>{
 const base=mkdtempSync(join(tmpdir(),"cas-idle-"));scratch.push(base);
 const root=join(base,"cas"),real={run:casVolumeRunV1,say:()=>undefined,signal:quiet.signal};
 try{
  await ensureCasVolumeV1(root,real,{capacityBytes:256*1048576});
  const store=createCasStoreV1({root,policy:{...CAS_POLICY_V1,touchGranularityMs:0}});
  const digest=await store.put(Buffer.from("idle object"));
  expect(Buffer.from((await store.read(digest.hash))!).toString()).toBe("idle object");
  const collected=await collectCasV1({root,policy:CAS_POLICY_V1,unreferencedOnly:true,unreferencedStepBytes:Number.POSITIVE_INFINITY,areas:[]});
  expect(collected).toBeDefined();
  expect(existsSync(join(root,"v1","gc.lock"))).toBe(false);
  expect(holders(root)).toBe("");
  await casVolumeRunV1("/usr/bin/hdiutil",["detach",root],quiet.signal);
  expect(existsSync(join(root,"v1"))).toBe(false);
 }finally{await casVolumeRunV1("/usr/bin/hdiutil",["detach",root,"-force"],quiet.signal).catch(()=>undefined);}
},120000);

test.skipIf(process.platform!=="darwin")("a collection that has opened its lock is the only holder and the volume detaches once it has finished",async()=>{
 const base=mkdtempSync(join(tmpdir(),"cas-idle-"));scratch.push(base);
 const root=join(base,"cas"),real={run:casVolumeRunV1,say:()=>undefined,signal:quiet.signal};
 try{
  await ensureCasVolumeV1(root,real,{capacityBytes:256*1048576});
  let opened!:()=>void,allow!:()=>void;const seen=new Promise<void>(done=>{opened=done;}),gate=new Promise<void>(done=>{allow=done;});
  const running=collectCasV1({root,policy:CAS_POLICY_V1,unreferencedOnly:true,unreferencedStepBytes:Number.POSITIVE_INFINITY,areas:[],requireLock:true,openLock:async path=>{const {open}=await import("node:fs/promises");const handle=await open(path,"wx");opened();await gate;return handle;}});
  await seen;
  await expect(casVolumeRunV1("/usr/bin/hdiutil",["detach",root],quiet.signal)).rejects.toThrow();
  allow();await running;
  expect(holders(root)).toBe("");
  await casVolumeRunV1("/usr/bin/hdiutil",["detach",root],quiet.signal);
 }finally{await casVolumeRunV1("/usr/bin/hdiutil",["detach",root,"-force"],quiet.signal).catch(()=>undefined);}
},120000);
