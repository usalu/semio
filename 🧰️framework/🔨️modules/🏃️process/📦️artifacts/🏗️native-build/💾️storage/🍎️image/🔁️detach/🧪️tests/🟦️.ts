/** 🔁️ Tests for the busy-detach retry of a mounted image. */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import diagnosticCases from"./backing-diagnostic.json";
import{spawn,spawnSync}from"node:child_process";
import{mkdtempSync,realpathSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{requireNativeImageCensusV1,NATIVE_IMAGE_DETACH_POLICY_V1,createNativeImageDetachPortV1,detachNativeImageWithRetryV1,nativeImageDetachBackoffMillisecondsV1,nativeImageDetachBusyV1,nativeImageDetachSleepV1,parseNativeImageHoldersV1,createNativeImageBackingProbeV1,createNativeImageExecRunnerV1,nativeImageExitMessageV1,nativeImageHolderCountV1,waitNativeImageBackingFreeV1,type NativeImageDetachPortV1,type NativeImageHolderV1}from"../🟦️.ts";
const busy=()=>new Error("/usr/bin/hdiutil detach /x/m exited with status 16 signal null\nhdiutil: couldn't unmount \"disk11\" - Resource busy");
const holder:NativeImageHolderV1=Object.freeze({pid:4242,startMs:Date.UTC(2026,10,26,12,0,0),command:"node"});
const fake=(busyTimes:number,failure:()=>Error=busy)=>{
 const log={detaches:0,sleeps:[] as number[],said:[] as string[],census:0};
 const port:NativeImageDetachPortV1={detach:async()=>{log.detaches++;if(log.detaches<=busyTimes)throw failure();},nested:async()=>[],holders:async()=>{log.census++;return[holder];},sleep:async ms=>{log.sleeps.push(ms);}};
 return{log,port};
};
test("the policy and texts are closed, bilingual and bounded",()=>{
 const policy=NATIVE_IMAGE_DETACH_POLICY_V1,texts=schema.definitions.Texts.const;
 expect(policy.maximumAttempts).toBeGreaterThan(1);
 expect(policy.backoffMilliseconds.every((value,index,all)=>value>0&&(index===0||value>=all[index-1]!))).toBe(true);
 expect(policy.holderArguments).toContain("<mountPoint>");
 for(const row of Object.values(texts))expect(Object.keys(row).sort()).toEqual(["de","en"]);
 expect(validateJsonSchemaSubset({type:"object",required:["Policy","Texts"]},schema.definitions)).toEqual([]);
});
test("only a busy refusal is retryable, on every platform's wording",()=>{
 expect(nativeImageDetachBusyV1(busy())).toBe(true);
 expect(nativeImageDetachBusyV1(new Error("/usr/bin/umount /x exited with status 32 signal null\numount: /x: target is busy"))).toBe(true);
 expect(nativeImageDetachBusyV1(new Error("The process cannot access the file because it is being used by another process"))).toBe(true);
 expect(nativeImageDetachBusyV1(new Error("/usr/bin/hdiutil detach /x exited with status 1 signal null\nno such disk"))).toBe(false);
 expect(nativeImageDetachBusyV1("Resource busy")).toBe(true);
});
test("the back-off follows the declared steps and repeats the last",()=>{
 const steps=NATIVE_IMAGE_DETACH_POLICY_V1.backoffMilliseconds;
 expect(steps.map((_,index)=>nativeImageDetachBackoffMillisecondsV1(index))).toEqual([...steps]);
 expect(nativeImageDetachBackoffMillisecondsV1(999)).toBe(steps[steps.length-1]!);
 expect(nativeImageDetachBackoffMillisecondsV1(-3)).toBe(steps[0]!);
});
test("busy N times then success: N retries, N bilingual progress lines naming the holder, never forced",async()=>{
 const{log,port}=fake(3),said:string[]=[];
 await detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:line=>said.push(line),check:()=>{}});
 expect(log.detaches).toBe(4);
 expect(log.sleeps).toEqual([500,1000,2000]);
 expect(said.length).toBe(3);
 said.forEach((line,index)=>{expect(line).toContain("is busy (attempt "+(index+1)+" of "+NATIVE_IMAGE_DETACH_POLICY_V1.maximumAttempts+")");expect(line).toContain("ist belegt (Versuch "+(index+1)+" von ");expect(line).toContain("node pid 4242 start 2026-11-26T12:00:00.000Z");expect(line).toContain("/x/m");});
});
test("an image that never frees ends in a bilingual refusal naming the holders after the declared attempts",async()=>{
 const{log,port}=fake(Number.MAX_SAFE_INTEGER),said:string[]=[];
 const error=await detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:line=>said.push(line),check:()=>{}}).then(()=>undefined,reason=>reason as Error);
 const attempts=NATIVE_IMAGE_DETACH_POLICY_V1.maximumAttempts;
 expect(log.detaches).toBe(attempts);expect(log.sleeps.length).toBe(attempts-1);expect(said.length).toBe(attempts-1);
 expect(error?.message).toContain("stayed busy after "+attempts+" attempts");expect(error?.message).toContain("blieb nach "+attempts+" Versuchen belegt");expect(error?.message).toContain("node pid 4242");
 expect((error as Error&{cause?:unknown}).cause).toBeInstanceOf(Error);
});
test("a refusal that is not busy propagates at once",async()=>{
 const{log,port}=fake(5,()=>new Error("/usr/bin/hdiutil detach /x/m exited with status 1 signal null"));
 await expect(detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:()=>{},check:()=>{}})).rejects.toThrow("status 1");
 expect(log.detaches).toBe(1);expect(log.sleeps).toEqual([]);expect(log.census).toBe(0);
});
test("cancellation ends the wait and no further detach starts",async()=>{
 const{log,port}=fake(Number.MAX_SAFE_INTEGER);let cancelled=false;
 const sleeping:NativeImageDetachPortV1={...port,sleep:async ms=>{log.sleeps.push(ms);if(log.sleeps.length===2)cancelled=true;}};
 await expect(detachNativeImageWithRetryV1({port:sleeping,mountPoint:"/x/m",say:()=>{},check:()=>{if(cancelled)throw new Error("Cancelled\nAbgebrochen");}})).rejects.toThrow("Abgebrochen");
 expect(log.detaches).toBe(2);expect(log.sleeps.length).toBe(2);
});
test("an image that a concurrent detach already removed ends the loop quietly",async()=>{
 const{log,port}=fake(Number.MAX_SAFE_INTEGER);
 await detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:()=>{},check:()=>{},ready:()=>true});
 expect(log.detaches).toBe(1);expect(log.sleeps).toEqual([]);
});
test("the sleep stops as soon as the check throws",async()=>{
 let polls=0;const started=Date.now();
 await expect(nativeImageDetachSleepV1(()=>{if(++polls>2)throw new Error("Cancelled\nAbgebrochen");},5)(60000)).rejects.toThrow("Cancelled");
 expect(Date.now()-started).toBeLessThan(5000);
});
test("the macOS port detaches without force and reads the holders with lsof, enriched by the process identity",async()=>{
 const calls:string[][]=[];
 const listing='<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array><dict><key>image-path</key><string>/x/fixed.dmg</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk9s1</string><key>mount-point</key><string>/x/m</string></dict></array></dict></array></dict></plist>';
 const port=createNativeImageDetachPortV1({cwd:"/x",image:"/x/fixed.dmg",run:async(program,args)=>{calls.push([program,...args]);return program==="lsof"?"p10\ncnode\np11\ncbun\n":args[0]==="info"?listing:"";},sleep:async()=>{},startOf:pid=>pid*1000});
 await port.detach("/x/m");
 expect(calls).toEqual([["/usr/bin/hdiutil","info","-plist"],["/usr/bin/hdiutil","detach","/x/m"]]);
 expect(await port.holders("/x/m")).toEqual([{pid:10,command:"node",startMs:10000},{pid:11,command:"bun",startMs:11000}]);
 expect(calls[2]).toEqual(["lsof","-F","pc","+f","--","/x/m"]);
 const other=createNativeImageDetachPortV1({cwd:"/x",image:"/x/other.dmg",run:async(program,args)=>{calls.push([program,...args]);return args[0]==="info"?listing:"";},sleep:async()=>{}});
 const before=calls.length;await expect(other.detach("/x/m")).rejects.toThrow(/another image/u);
 expect(calls.slice(before).some(call=>call[1]==="detach")).toBe(false);
 const silent=createNativeImageDetachPortV1({cwd:"/x",run:async()=>{throw new Error("lsof exited with status 1 signal null");},sleep:async()=>{}});
 expect(await silent.holders("/x/m")).toEqual([]);
});
test("the holder parser reads the lsof field output",()=>{
 expect(parseNativeImageHoldersV1("p30\ncnode\nf1\np7\ncsh\np30\ncdup\nzzz\np0\ncbad\n")).toEqual([{pid:7,command:"sh"},{pid:30,command:"node"}]);
 expect(parseNativeImageHoldersV1("")).toEqual([]);
});
test("the parser equals the real lsof on a real holder (third-party oracle)",async()=>{
 if(process.platform==="win32"||spawnSync("lsof",["-v"]).error)return;
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"detach-holder-")));
 const child=spawn("sleep",["30"],{cwd:directory,stdio:"ignore"});
 try{
  await new Promise(resolve=>setTimeout(resolve,300));
  const real=spawnSync("lsof",["-F","pc","--",directory],{encoding:"utf8"});
  const found=parseNativeImageHoldersV1(String(real.stdout)).find(row=>row.pid===child.pid);
  expect(found?.command).toBe("sleep");
 }finally{child.kill();rmSync(directory,{recursive:true,force:true});}
});

const table=(rows:readonly string[])=>rows.map(row=>row+" (apfs, local, nobrowse)").join("\n")+"\n";
test("the macOS port lists only the mounts strictly inside, deepest first",async()=>{
 const text=table(["/dev/disk9s1 on /x/m (x)","/dev/disk10s1 on /x/m/u/l/a","/dev/disk11s1 on /x/m/u","/dev/disk12s1 on /x/mm/u","/dev/disk13s1 on /y"].map(row=>row.replace(" (x)","")));
 const calls:string[][]=[];
 const port=createNativeImageDetachPortV1({cwd:"/x",run:async(program,args)=>{calls.push([program,...args]);return text;},sleep:async()=>{}});
 expect(await port.nested("/x/m")).toEqual(["/x/m/u/l/a","/x/m/u"]);
 expect(calls[0]).toEqual(["/sbin/mount"]);
 expect(await createNativeImageDetachPortV1({cwd:"/x",run:async()=>"garbage",sleep:async()=>{}}).nested("/x/m")).toEqual([]);
});
test("a nested mount is detached first, deepest first, never forced, then the parent",async()=>{
 const order:string[]=[];
 const port:NativeImageDetachPortV1={detach:async point=>{order.push(point);},nested:async()=>["/x/m/u/l/a","/x/m/u"],holders:async()=>[],sleep:async()=>{}};
 await detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:()=>{},check:()=>{}});
 expect(order).toEqual(["/x/m/u/l/a","/x/m/u","/x/m"]);
});
test("a nested mount that is busy is retried like the parent and its holders are reported",async()=>{
 const log={detaches:[] as string[]};let busyLeft=2;
 const port:NativeImageDetachPortV1={detach:async point=>{log.detaches.push(point);if(point!=="/x/m"&&busyLeft-->0)throw busy();},nested:async()=>["/x/m/u/l/a"],holders:async point=>point==="/x/m/u/l/a"?[holder]:[],sleep:async()=>{}};
 const said:string[]=[];
 await detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:line=>said.push(line),check:()=>{}});
 expect(log.detaches).toEqual(["/x/m/u/l/a","/x/m/u/l/a","/x/m/u/l/a","/x/m"]);
 expect(said[0]).toContain("nested mount /x/m/u/l/a");expect(said[0]).toContain("node pid 4242");
});
test("the exhausted refusal names the nested mounts instead of none visible",async()=>{
 const port:NativeImageDetachPortV1={detach:async()=>{throw busy();},nested:async()=>["/x/m/u/l/a"],holders:async()=>[],sleep:async()=>{}};
 const error=await detachNativeImageWithRetryV1({port,mountPoint:"/x/m",say:()=>{},check:()=>{}}).then(()=>undefined,reason=>reason as Error);
 expect(error?.message).toContain("holders: nested mount /x/m/u/l/a");expect(error?.message).not.toContain("none visible");expect(error?.message).toContain("Halter: verschachtelter Mount /x/m/u/l/a");
});

const backingWait=(held:readonly boolean[])=>{
 const log={probes:0,sleeps:[] as number[],clock:0};
 const port={held:async()=>held[Math.min(log.probes++,held.length-1)]!,now:()=>log.clock,sleep:async(ms:number)=>{log.sleeps.push(ms);log.clock+=ms;}};
 return{log,port};
};
test("the backing wait polls a held backing twice and resizes only once it is free",async()=>{
 const{log,port}=backingWait([true,true,false]);
 await waitNativeImageBackingFreeV1({port,check:()=>{}});
 expect(log.probes).toBe(3);expect(log.sleeps).toEqual([NATIVE_IMAGE_DETACH_POLICY_V1.backingPollMilliseconds,NATIVE_IMAGE_DETACH_POLICY_V1.backingPollMilliseconds]);
});
test("a free backing is not waited for",async()=>{
 const{log,port}=backingWait([false]);
 await waitNativeImageBackingFreeV1({port,check:()=>{}});
 expect(log.probes).toBe(1);expect(log.sleeps).toEqual([]);
});
test("a backing that stays held ends in a bilingual refusal at the bounded deadline on the injected clock",async()=>{
 const{log,port}=backingWait([true]);
 const error=await waitNativeImageBackingFreeV1({port,check:()=>{},image:"/x/fixed.dmg"}).then(()=>undefined,reason=>reason as Error);
 expect(error?.message).toContain("/x/fixed.dmg");expect(error?.message).toContain("Abbild");
 expect(log.clock).toBeGreaterThanOrEqual(NATIVE_IMAGE_DETACH_POLICY_V1.backingDeadlineMilliseconds);expect(log.clock).toBeLessThan(NATIVE_IMAGE_DETACH_POLICY_V1.backingDeadlineMilliseconds+NATIVE_IMAGE_DETACH_POLICY_V1.backingPollMilliseconds);
});
test("cancellation ends the backing wait before any further probe or sleep",async()=>{
 const{log,port}=backingWait([true]);let polled=0;
 const error=await waitNativeImageBackingFreeV1({port,check:()=>{if(polled++>=1)throw new Error("Cancelled");}}).then(()=>undefined,reason=>reason as Error);
 expect(error?.message).toBe("Cancelled");expect(log.sleeps.length).toBe(0);expect(log.probes).toBe(1);
});
test("a backing held by a stale attachment is released once it has been held for the stale window, and a refused release leaves the wait to its deadline",async()=>{
 const stale=NATIVE_IMAGE_DETACH_POLICY_V1.backingStaleMilliseconds;
 const freed=backingWait([true]),state={released:0,attached:true},port={...freed.port,held:async()=>state.attached,release:async()=>{state.released++;state.attached=false;return true;}};
 await waitNativeImageBackingFreeV1({port,check:()=>{}});
 expect(state.released).toBe(1);expect(freed.log.clock).toBeGreaterThanOrEqual(stale);expect(freed.log.clock).toBeLessThan(stale+NATIVE_IMAGE_DETACH_POLICY_V1.backingPollMilliseconds);
 const refused=backingWait([true]),tries={count:0},refusing={...refused.port,release:async()=>{tries.count++;return false;}};
 const error=await waitNativeImageBackingFreeV1({port:refusing,check:()=>{},image:"/x/fixed.dmg"}).then(()=>undefined,reason=>reason as Error);
 expect(error?.message).toContain("/x/fixed.dmg");expect(tries.count).toBe(Math.floor(NATIVE_IMAGE_DETACH_POLICY_V1.backingDeadlineMilliseconds/stale));
});
test("the backing probe detaches an attached image politely and reports nothing to release for an unattached one",async()=>{
 const image="/x/fixed.dmg",plist=(rows:string)=>`<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array>${rows}</array></dict></plist>`;
 const row=`<dict><key>image-path</key><string>${image}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk9</string></dict></array></dict>`;
 const calls:string[][]=[],make=(info:string,busy:boolean)=>createNativeImageBackingProbeV1({image,ownPid:1,run:async(program,args)=>{calls.push([program,...args]);if(args.includes("info"))return info;if(busy)throw new Error("hdiutil exited with status 16 signal null");return "";}});
 expect(await make(plist(""),false).release()).toBe(false);expect(calls.some(call=>call.includes("detach"))).toBe(false);
 expect(await make(plist(row),true).release()).toBe(false);
 expect(calls.filter(call=>call.includes("detach")).every(call=>!call.includes("-force"))).toBe(true);
});
test("the backing probe says held for an attachment of the image or another process holding it, free otherwise",async()=>{
 const image="/x/fixed.dmg",plist=(rows:string)=>`<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array>${rows}</array></dict></plist>`;
 const row=`<dict><key>image-path</key><string>${image}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk9</string></dict></array></dict>`;
 const probe=(info:string,lsof:string|Error)=>createNativeImageBackingProbeV1({image,ownPid:1,run:async(program,args)=>{if(program==="lsof"){if(lsof instanceof Error)throw lsof;return lsof;}if(args.includes("info"))return info;throw new Error("unexpected "+program);}}).held();
 expect(await probe(plist(row),new Error("lsof exited with status 1 signal null"))).toBe(true);
 expect(await probe(plist(""),"p77\ncnode\n")).toBe(true);
 expect(await probe(plist(""),"p1\ncself\n")).toBe(false);
 expect(await probe(plist(""),"")).toBe(false);
 expect(await probe(plist(""),new Error("lsof exited with status 2 signal null"))).toBe(true);
});
test.each(diagnosticCases)("an unreadable backing census stays held and preserves its cause at the deadline: $message",async({message,expected})=>{
 const image="/x/fixed.dmg",plist='<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array></array></dict></plist>',clock={value:0};
 const probe=createNativeImageBackingProbeV1({image,run:async(program)=>{if(program==="lsof")throw Error(message);return plist;}});
 const error=await waitNativeImageBackingFreeV1({image,check:()=>{},port:{...probe,now:()=>clock.value,sleep:async ms=>{clock.value+=ms;}}}).then(()=>undefined,reason=>reason as Error);
 using db=new Database(":memory:");expect(db.query("select instr(?1,?2)>0 as found").get(error?.message??"",expected)).toEqual({found:1});expect(error?.message).toContain("Image file is busy");
});
test("the holder census declares the accepted lsof statuses to the runner and never parses an error message",async()=>{
 const seen:unknown[]=[];
 const none=await nativeImageHolderCountV1(async(program,args,signal,expected)=>{seen.push([program,signal,expected]);return"";},"/x/m");
 expect(none).toBe(0);
 expect(seen).toEqual([["lsof",undefined,{acceptedStatuses:NATIVE_IMAGE_DETACH_POLICY_V1.holderAcceptedStatuses,holderCensus:true}]]);
 expect(NATIVE_IMAGE_DETACH_POLICY_V1.holderAcceptedStatuses).toEqual([0,1]);
 expect(await nativeImageHolderCountV1(async()=>"p1\ncself\np42\ncnode\n","/x/m",1)).toBe(1);
 await expect(nativeImageHolderCountV1(async()=>{throw new Error("lsof exited with status 1 signal null");},"/x/m")).rejects.toThrow(/status 1/u);
});

test("a failed command is worded as an exit with its status and signal, other failures keep their message",()=>{
 expect(nativeImageExitMessageV1("lsof",["-F","pc","--","/x"],{code:1,signal:null,message:"Command failed"})).toBe("lsof -F pc -- /x exited with status 1 signal null");
 expect(nativeImageExitMessageV1("/usr/bin/hdiutil",["detach","/x"],{code:16,message:"Command failed",stderr:"Resource busy\n"})).toBe("/usr/bin/hdiutil detach /x exited with status 16 signal null\nResource busy");
 expect(nativeImageExitMessageV1("lsof",[],{code:null,signal:"SIGTERM",message:"killed"})).toBe("lsof exited with status null signal SIGTERM");
 expect(nativeImageExitMessageV1("nope",["a"],{code:"ENOENT",message:"spawn nope ENOENT"})).toBe("nope a: spawn nope ENOENT");
 expect(nativeImageDetachBusyV1(new Error(nativeImageExitMessageV1("/usr/bin/hdiutil",["detach","/x"],{code:16,message:"x"})))).toBe(true);
});
test.skipIf(process.platform==="win32")("the system runner reads an empty holder census (lsof status 1) as none and a free backing as free",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-exec-runner-")),image=join(directory,"fixed.dmg");
 try{
  await Bun.write(image,"x");
  const run=createNativeImageExecRunnerV1({timeout:30000,maxBuffer:1048576}),failure=await run("/bin/sh",["-c","echo busy >&2; exit 16"]).catch((error:Error)=>error);
  expect(failure).toBeInstanceOf(Error);
  expect((failure as Error).message).toContain(" exited with status 16 signal null");
  expect(nativeImageDetachBusyV1(failure)).toBe(true);
  await expect(nativeImageHolderCountV1(run,directory)).rejects.toThrow(/status 1/u);
  expect(await run("lsof",["-F","pc","--",image],undefined,{acceptedStatuses:[0,1],holderCensus:true})).toBe("");
  expect(await run("/bin/sh",["-c","echo none; exit 1"],undefined,{acceptedStatuses:[0,1]})).toBe("none\n");
  await expect(run("/bin/sh",["-c","exit 2"],undefined,{acceptedStatuses:[0,1]})).rejects.toThrow(/status 2/u);
  if(process.platform==="darwin")expect(await createNativeImageBackingProbeV1({image,run}).held()).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a holder census with the file-set lines of newer lsof is read as the records it holds, an empty or torn census stays refused",()=>{
 const expected={acceptedStatuses:[0,1],holderCensus:true},ask=(stdout:string,status=0)=>requireNativeImageCensusV1("lsof",["-F","pc"],{status,signal:null,stdout,stderr:""},expected);
 expect(parseNativeImageHoldersV1(ask("p42\ncsleep\nfcwd\nftxt\np7\nczsh\nfcwd\n"))).toEqual([{pid:7,command:"zsh"},{pid:42,command:"sleep"}]);
 expect(ask("",1)).toBe("");
 expect(()=>ask("p42\nfcwd\n")).toThrow();
});

import staleBackingCases from "./stale-backing.json" with {type:"json"};
test.each(staleBackingCases)("$id", async row=>{
 const image="/x/fixed.dmg",device="/dev/disk14";
 const inventory=(state:string)=>{
  const at=state==="foreign"?"/other/fixed.dmg":image;
  const rowAtPath=`<dict><key>image-path</key><string>${at}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>${device}</string></dict><dict><key>dev-entry</key><string>/dev/disk15</string>${state==="mounted"?"<key>mount-point</key><string>/x/m</string>":""}</dict></array></dict>`;
  return `<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array>${state==="absent"?"":rowAtPath}</array></dict></plist>`;
 };
 let observed=0,checks=0;
 const commands:string[][]=[];
 const probe=createNativeImageBackingProbeV1({
  image,...row.proof==="missing"?{}:{verifyRelease:async()=>{if(++checks===2&&row.proof==="lost")throw Error("custody lost");}},
  run:async(_program,args)=>{
   if(args[0]==="info")return inventory(row.listings[Math.min(observed++,row.listings.length-1)]!);
   commands.push([...args]);
   if(row.busy)throw Error("hdiutil exited with status 16 signal null");
   return "";
  },
 });
 using db=new Database(":memory:");
 expect(db.query(`select case when ?1='live' and ?2='unmounted' and ?3='unmounted' then 1 else 0 end issued`).get(row.proof,row.listings[0]!,row.listings[2]!)).toEqual({issued:Number(row.command)});
 expect(await probe.release()).toBe(row.detached);
 expect(commands).toEqual(row.command?[["detach",device]]:[]);
 if(row.command)expect(checks).toBe(2);
});
