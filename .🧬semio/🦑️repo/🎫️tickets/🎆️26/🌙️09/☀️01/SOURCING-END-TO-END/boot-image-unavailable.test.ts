import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{existsSync,mkdirSync,rmSync}from"node:fs";
import{join}from"node:path";
import{healNativeLeakedImagesV1,healNativeProcessBootV1,NativeBootImageRecoveryUnavailableV1,nativeBootLedgerDirectoryV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🩺️heal/🟦️.ts";
import{nativeBootLedgerPathV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🟦️.ts";
import fixture from"./boot-image-unavailable.json" with{type:"json"};

test("unsupported image recovery refuses without observation, detach or a success stamp",async()=>{
 const root=join(import.meta.dir,"🗑️generated","boot-image-unavailable"),leaseDirectory=join(root,".cache","b","c"),stamp=nativeBootLedgerPathV1(nativeBootLedgerDirectoryV1(leaseDirectory),leaseDirectory+"#images")+".stamp";mkdirSync(leaseDirectory,{recursive:true});
 const db=new Database(":memory:");try{for(const row of fixture.cases){let calls=0;const controller=new AbortController();if(row.cancelled)controller.abort(Error("cancelled"));const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};const host={clock:async()=>{calls++;throw Error("unexpected clock");},capture:async()=>{calls++;throw Error("unexpected host");}},roster=async()=>{calls++;return[];};let outcome="";try{await healNativeLeakedImagesV1({leaseDirectory,control,host,roster});}catch(error){outcome=error instanceof NativeBootImageRecoveryUnavailableV1?"unavailable":String(error).includes("cancelled")?"cancelled":"other";}const oracle=db.query("select case when ? then 'cancelled' else 'unavailable' end as value").get(Number(row.cancelled)) as {value:string};expect(outcome).toBe(oracle.value);expect(outcome).toBe(row.outcome);expect(calls).toBe(0);expect(existsSync(stamp)).toBe(false);}}finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("tool recovery completes before image unavailability is reported",async()=>{
 const root=join(import.meta.dir,"🗑️generated","boot-image-progress"),leaseDirectory=join(root,".cache","b","c"),events:string[]=[];mkdirSync(join(leaseDirectory,"claims"),{recursive:true});
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:(event:{resource:string})=>{events.push(event.resource);},yieldContinuation:async()=>{}},host={clock:async()=>({bootSession:"1E4A0CBE-3710-481F-9614-F8F1FCBD61D0",bootEpochMs:Date.now()}),capture:async()=>{throw Error("unexpected host");}};
 try{await healNativeProcessBootV1({leaseDirectory,control,host,roster:async()=>{throw Error("unexpected roster");}});expect(events).toContain("boot-recovery:unavailable:images");expect(events.some(event=>event.startsWith("boot-recovery:failed:"))).toBe(false);expect(existsSync(nativeBootLedgerPathV1(nativeBootLedgerDirectoryV1(leaseDirectory),leaseDirectory+"#images")+".stamp")).toBe(false);}finally{rmSync(root,{recursive:true,force:true});}
});
