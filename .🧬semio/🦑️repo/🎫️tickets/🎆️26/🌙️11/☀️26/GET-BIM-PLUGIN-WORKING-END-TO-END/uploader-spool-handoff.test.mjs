import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir,mkdtemp,rm,unlink,writeFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { drainMountedUploaderTurnV1,prepareMountedUploaderHandoffV1 } from "./uploader-spool-handoff.ts";
import { mountedUploaderDescriptorV1 } from "./uploader-mounted-owner.ts";
const {createNativeImageSharedReaderV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤲️shared-read/🟦️.ts"));
import fixture from "./uploader-spool-handoff.json" with {type:"json"};
const lib=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const units=join(lib,"⚡️caching/🦀️cargo/🗃️unit-cache"),casPackage=join(lib,"🏗️build/🗄️cas");
const {publishBuildRunV1}=await import(join(units,"💾️store/🟦️.ts"));
const {enqueueUploadV1}=await import(join(units,"🛰️fleet/📤️uploader/🟦️.ts"));
const {casObjectPathV1}=await import(join(casPackage,"🗃️store/🟦️.ts"));
const {readCasPinsV1}=await import(join(casPackage,"📌️pins/🟦️.ts"));

test("a parked Rust queue can receive independent CAS pins only for a complete stable snapshot",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?1=1 and ?2=1 and ?3=1 and ?4=1 then 1 else 0 end as allowed");
 const parent=new URL("./🗑️generated/",import.meta.url);
 await mkdir(parent,{recursive:true});
 for(const row of fixture){
  const area=await mkdtemp(fileURLToPath(new URL("./uploader-handoff-",parent))),root=join(area,"rust","m","u"),hostCas=join(area,"cas"),out=join(area,"output"),cwd=join(area,"source");
  const mounted=mountedUploaderDescriptorV1({controlDirectory:join(area,"control"),leaseDirectory:join(area,"leases","m","data"),leasesDirectory:join(area,"leases"),rustDirectory:join(area,"rust"),unitRoot:root});
  const previous=process.env.SEMIO_CAS_ROOT;
  let receipt;
  try{
   process.env.SEMIO_CAS_ROOT=hostCas;
   await Promise.all([mkdir(out),mkdir(cwd)]);
   await writeFile(join(out,"result.txt"),"exact output");
   const localKey="e".repeat(64),entry=publishBuildRunV1(root,{key:localKey,package:"handoff",cwd,laneRoot:undefined,directives:{files:[],variables:[]},environment:{},outDir:out,stdout:"exact stdout",stderr:"exact stderr",stampDirectory:undefined});
   const job={version:1,key:"a".repeat(64),localKey,slot:"2".repeat(64),crate:"handoff",cwd,workspace:null,laneRoot:null,owner:"t:1:aa",claimed:false,run:true,costMs:1,platform:{version:1,os:"darwin",arch:"arm64",host:"h",rustc:"3".repeat(64),toolchain:"",linker:"",cpu:""},queuedMs:Date.now()};
   expect(enqueueUploadV1(root,job,8)).toBe(true);
   const pinCheck=()=>readCasPinsV1(hostCas,Date.now());
   const pinInput={root,hostCas,maximum:{jobs:8,recordBytes:4096,digests:8},signal:new AbortController().signal};
   if(!row.presentBefore)await unlink(casObjectPathV1(hostCas,entry.outputs[0].sha256));
   let held=0,mountChanged=false;
   const port={reader:createNativeImageSharedReaderV1,ancestry:()=>{},receipt:()=>({dev:1,ino:10,size:100}),
    inventory:async()=>[mounted.leases,mounted.rust].map(image=>({image:image.backing,mounts:[image.root]})),
    acquire:async()=>{held++;return{release(){held--;}};},
    stat:path=>{
     const backing=[mounted.leases.backing,mounted.rust.backing].includes(path);
     const dev=[mounted.leases.root,mounted.leaseDirectory].includes(path)?2:[mounted.rust.root,mounted.unitRoot].includes(path)?3:1;
     return{dev,ino:backing?10:path===mounted.unitRoot&&mountChanged?21:20,size:backing?100:0,nlink:1,isDirectory:()=>!backing,isFile:()=>backing,isSymbolicLink:()=>false};
    }};
   const attempt=prepareMountedUploaderHandoffV1(pinInput,mounted,100,port,{afterPin:async()=>{
    expect(held).toBe(2);
    if(!row.stable)expect(enqueueUploadV1(root,{...job,key:"b".repeat(64)},8)).toBe(true);
    if(!row.presentAfter)await unlink(casObjectPathV1(hostCas,entry.outputs[0].sha256));
    mountChanged=!row.mountStable;
   }});
   const allowed=Boolean(oracle.get(Number(row.presentBefore),Number(row.presentAfter),Number(row.stable),Number(row.mountStable)).allowed);
   expect(allowed,row.name).toBe(row.allowed);
   if(allowed){
    receipt=await attempt;
    expect(receipt).toMatchObject({jobs:1,objects:3});
    expect(new Set((await pinCheck()).values())).toEqual(new Set([receipt.holder]));
    expect(held).toBe(0);
    const renewSignal=new AbortController();
    await Bun.sleep(3);
    const expires=await receipt.renew(renewSignal.signal);
    expect(expires).toBeGreaterThan(receipt.expiresAtMs);
    expect(held).toBe(0);
    expect(new Set((await pinCheck()).values())).toEqual(new Set([receipt.holder]));
    renewSignal.abort(Error("park cancellation"));
    await expect(receipt.renew(renewSignal.signal)).rejects.toThrow("park cancellation");
    expect(new Set((await pinCheck()).values())).toEqual(new Set([receipt.holder]));
    await receipt.release();
    await expect(receipt.renew()).rejects.toThrow("closed spool handoff pin");
    expect((await pinCheck()).size).toBe(0);
    const events=[];
    const turn=await drainMountedUploaderTurnV1(pinInput,mounted,{leaseMs:100,turnMs:20},port,{},async(current,_environment,options)=>{
     expect(current).toBe(root);
     expect(held).toBe(2);
     expect((await pinCheck()).size).toBe(3);
     events.push("started");
     await new Promise(done=>options.signal.addEventListener("abort",done,{once:true}));
     events.push("cancelled");
     await Bun.sleep(5);
     expect(held).toBe(2);
     expect((await pinCheck()).size).toBe(3);
     events.push("settled");
     return {uploaded:0,failed:0,dropped:0};
    });
    try{
     expect(events).toEqual(["started","cancelled","settled"]);
     expect(held).toBe(0);
     expect(turn.handoff.jobs).toBe(1);
     expect(new Set((await pinCheck()).values())).toEqual(new Set([turn.handoff.holder]));
    }finally{await turn.handoff.release();}
   }else{
    await expect(attempt).rejects.toThrow(row.error);
    expect((await pinCheck()).size).toBe(0);
   }
   expect(held).toBe(0);
  }finally{
   await receipt?.release();
   if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;
   await rm(area,{recursive:true,force:true});
  }
 }
});
