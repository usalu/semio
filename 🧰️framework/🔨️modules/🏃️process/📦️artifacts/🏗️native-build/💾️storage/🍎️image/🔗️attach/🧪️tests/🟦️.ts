/** 🔗️ Tests for the attach that recovers from the sibling volume of a killed in-place kick: the fault is reproduced on a real image and the result is read back with the operating system's own tools. */
import{afterAll,beforeAll,expect,test}from"bun:test";
import{fileURLToPath}from"node:url";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nativeImageInformationV1}from"../../📥️information/🟦️.ts";
import{NativeImageInventoryExhaustedErrorV1}from"../../📥️information/🟦️.ts";
import{NativeImageAttachDeadlineErrorV1}from"../../🚪️attach-admission/🟦️.ts";
import retryCases from"./retry.json"with{type:"json"};
import{nativeImageIsAsifV1}from"../../🩺️storagekit/🟦️.ts";
import{attachNativeImageV1,detachDeadOwnerNativeImageV1,removeNativeImageSiblingVolumesV1}from"../🟦️.ts";
const tool=(program:string,args:string[])=>spawnSync(program,args,{encoding:"utf8"});
const plist=(image:string,entities:string)=>`<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>images</key><array><dict><key>image-path</key><string>${image}</string><key>system-entities</key><array>${entities}</array></dict></array></dict></plist>`;
const entity=(device:string,mount?:string)=>`<dict><key>dev-entry</key><string>${device}</string>${mount===undefined?"":`<key>mount-point</key><string>${mount}</string>`}</dict>`;
let root="";
beforeAll(()=>{root=realpathSync(mkdtempSync(join(tmpdir(),"semio-attach-")));});
afterAll(()=>{rmSync(root,{recursive:true,force:true});});

test("a failed attach of an image that is already mounted is never touched and keeps its own error",async()=>{
 const calls:string[]=[],image="/i/fixed.dmg",run=async(program:string,args:readonly string[])=>{
  calls.push(program+" "+args.join(" "));
  if(program==="/usr/sbin/diskutil"&&args[0]==="image")throw Error("Failed to mount the volume");
  if(program==="/usr/bin/hdiutil")return plist(image,entity("/dev/disk4")+entity("/dev/disk4s1","/Volumes/other"));
  throw Error("unexpected "+program);
 };
 await expect(attachNativeImageV1(run,"/i/m",image)).rejects.toThrow("Failed to mount the volume");
 expect(calls.filter(row=>/apfs|detach/u.test(row))).toEqual([]);
 expect(await removeNativeImageSiblingVolumesV1(run,image)).toBe(false);
});

test("a failed attach without a sibling volume detaches what the recovery attached and keeps its own error",async()=>{
 const calls:string[]=[],image="/i/fixed.dmg";let attached=false;
 const run=async(program:string,args:readonly string[])=>{
  calls.push(program+" "+args.join(" "));
  if(program==="/usr/sbin/diskutil"&&args[0]==="image"){if(args.includes("--noMount")){attached=true;return"";}throw Error("Failed to mount the volume");}
  if(program==="/usr/bin/hdiutil"&&args[0]==="info")return attached?plist(image,entity("/dev/disk4")+entity("/dev/disk5")):`<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array/></dict></plist>`;
  if(program==="/usr/bin/hdiutil"&&args[0]==="detach"){attached=false;return"";}
  if(program==="/usr/sbin/diskutil"&&args[0]==="apfs")return args[2]==="disk5"?`<?xml version="1.0"?><plist version="1.0"><dict><key>Containers</key><array><dict><key>Volumes</key><array><dict><key>Name</key><string>semio</string><key>DeviceIdentifier</key><string>disk5s1</string></dict></array></dict></array></dict></plist>`:(()=>{throw Error("not a container");})();
  throw Error("unexpected "+program);
 };
 await expect(attachNativeImageV1(run,"/i/m",image)).rejects.toThrow("Failed to mount the volume");
 expect(calls.some(row=>row.includes("deleteVolume"))).toBe(false);expect(calls.includes("/usr/bin/hdiutil detach /dev/disk4")).toBe(true);expect(attached).toBe(false);
});

test.skipIf(process.platform!=="darwin")("an image with a leftover semio-trim volume attaches at its mount point after the recovery and ends with one volume",async()=>{
 const image=join(root,"fixed.dmg"),mount=join(root,"m"),run=async(program:string,args:readonly string[])=>{const done=tool(program,[...args]);if(done.status!==0)throw Error(`${program} ${args.join(" ")}: ${done.stdout}${done.stderr}`);return done.stdout;};
 try{
  expect(tool("/usr/bin/hdiutil",["create","-size","600m","-type","UDIF","-layout","GPTSPUD","-fs","Case-sensitive APFS","-volname","semio",image]).status).toBe(0);
  const attached=tool("/usr/sbin/diskutil",["image","attach","--noMount","--nobrowse",image]).stdout,container=/(\/dev\/disk\d+)\s+Apple_APFS_Container/u.exec(attached)?.[1],whole=/(\/dev\/disk\d+)\s+GUID_partition_scheme/u.exec(attached)?.[1];
  expect(container).toBeDefined();console.log(`trial-device ${whole} ${image}`);
  expect(tool("/usr/sbin/diskutil",["apfs","addVolume",container!.slice(5),"Case-sensitive APFS","semio-trim","-nomount"]).status).toBe(0);
  expect(tool("/usr/bin/hdiutil",["detach",whole!]).status).toBe(0);
  mkdirSync(mount);
  expect(tool("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",mount,image]).status).not.toBe(0);
  await attachNativeImageV1(run,mount,image);
  console.log(`trial-device ${(nativeImageInformationV1(tool("/usr/bin/hdiutil",["info","-plist"]).stdout).images as Record<string,unknown>[]).filter(entry=>entry["image-path"]===image).flatMap(entry=>entry["system-entities"] as Record<string,unknown>[]).map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value))} ${image}`);
  expect(statSync(mount).dev).not.toBe(statSync(root).dev);
  const info=nativeImageInformationV1(tool("/usr/bin/hdiutil",["info","-plist"]).stdout),row=(info.images as Record<string,unknown>[]).find(entry=>entry["image-path"]===image)!,device=(row["system-entities"] as Record<string,unknown>[]).map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value)&&value!==whole)!;
  const names=((nativeImageInformationV1(tool("/usr/sbin/diskutil",["apfs","list","-plist",...(row["system-entities"] as Record<string,unknown>[]).map(entry=>entry["dev-entry"] as string).filter(value=>/^\/dev\/disk\d+$/u.test(value)).slice(1,2).map(value=>value.slice(5))]).stdout).Containers as Record<string,unknown>[])??[]).flatMap(entry=>(entry.Volumes as Record<string,unknown>[]).map(volume=>volume.Name));
  console.log(`trial-device ${device} ${image}`);
  expect(device).toBeDefined();expect(names).toEqual(["semio"]);
 }finally{
  const info=tool("/usr/bin/hdiutil",["info","-plist"]).stdout,row=(nativeImageInformationV1(info).images as Record<string,unknown>[]).find(entry=>entry["image-path"]===image);
  const device=(row?.["system-entities"] as Record<string,unknown>[]|undefined)?.map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value));
  if(device!==undefined)tool("/usr/bin/hdiutil",["detach","-force",device]);
 }
},240000);

const quick=(sleeps:number[]=[],dead=true,kit:"healthy"|"wedged"="healthy")=>({sleep:async(milliseconds:number)=>{sleeps.push(milliseconds);},alive:()=>!dead,storageKit:async()=>kit});
const pidPlist=(image:string,pid:number,entities:string)=>plist(image,entities).replace("<key>system-entities</key>",`<key>hdid-pid</key><integer>${pid}</integer><key>system-entities</key>`);

test("an attach that hit its hold bound is repeated with the declared back-off, each time after the stranded image was detached, and ends in the typed refusal that names the deadline as its cause",async()=>{
 const calls:string[]=[],sleeps:number[]=[],image="/i/fixed.dmg",deadline=new NativeImageAttachDeadlineErrorV1(90000);
 const run=async(program:string,args:readonly string[])=>{
  calls.push(program+" "+args.join(" "));
  if(program==="/usr/sbin/diskutil"&&args[0]==="image")throw deadline;
  if(program==="/usr/bin/hdiutil"&&args[0]==="attach")throw deadline;
  if(program==="/usr/bin/hdiutil"&&args[0]==="info")return plist(image,entity("/dev/disk4"));
  if(program==="/usr/bin/hdiutil"&&args[0]==="detach")return"";
  throw Error("unexpected "+program);
 };
 const failure=await attachNativeImageV1(run,"/i/m",image,quick(sleeps)).then(()=>undefined,error=>error as Error);
 expect(String(failure?.message),"typed refusal with the code").toContain("attach-timeout");
 expect(failure?.cause).toBe(deadline);
 expect(calls.filter(row=>row.startsWith("/usr/sbin/diskutil image attach")),"only the first attempt asks the hanging tool").toHaveLength(1);
 expect(calls.filter(row=>row.startsWith("/usr/bin/hdiutil attach -nobrowse -owners on -mountpoint /i/m")),"the later attempts use the reliable primitive").toHaveLength(3);
 expect(sleeps).toEqual([2000,5000,10000]);
 expect(calls.filter(row=>row==="/usr/bin/hdiutil detach /dev/disk4").length).toBeGreaterThanOrEqual(4);
});

test("an attach that failed but finished late counts as attached and is never repeated",async()=>{
 const calls:string[]=[],image="/i/fixed.dmg",run=async(program:string,args:readonly string[])=>{
  calls.push(program+" "+args.join(" "));
  if(program==="/usr/sbin/diskutil")throw new NativeImageAttachDeadlineErrorV1(90000);
  return plist(image,entity("/dev/disk4")+entity("/dev/disk4s1","/i/m"));
 };
 expect(await attachNativeImageV1(run,"/i/m",image,quick())).toBe("");
 expect(calls.filter(row=>row.startsWith("/usr/sbin/diskutil"))).toHaveLength(1);
});

test("a busy attach is repeated and succeeds; a stale attachment of a dead owner is force-detached first and one of a live owner never",async()=>{
 const image="/i/fixed.dmg";
 for(const dead of[true,false]){
  const calls:string[]=[];let attaches=0;
  const run=async(program:string,args:readonly string[])=>{
   calls.push(program+" "+args.join(" "));
   if(program==="/usr/sbin/diskutil"){attaches++;if(attaches<3)throw Error("Resource busy");return"attached";}
   if(args[0]==="info")return pidPlist(image,4242,entity("/dev/disk4"));
   return"";
  };
  expect(await attachNativeImageV1(run,"/i/m",image,quick([],dead))).toBe("attached");
  expect(attaches).toBe(3);
  expect(calls.includes("/usr/bin/hdiutil detach -force /dev/disk4"),`dead ${dead}`).toBe(false);
 }
});

test("the detach of a dead owner's stale attachment is forced only after a polite refusal, and never on a device that another image now holds",async()=>{
 const image="/i/fixed.dmg";
 for(const reused of[false,true]){
  const calls:string[]=[];let reads=0;
  const run=async(program:string,args:readonly string[])=>{
   calls.push(program+" "+args.join(" "));
   if(args[0]==="info"){reads++;return reused&&reads>=2?plist("/Users/u/.cache/semio/cas.sparsebundle",entity("/dev/disk4s1","/Users/u/.cache/semio/cas")):pidPlist(image,4242,entity("/dev/disk4"));}
   if(args[0]==="detach"&&!args.includes("-force"))throw Error("hdiutil detach exited with status 16 signal null");
   return"";
  };
  expect(await detachDeadOwnerNativeImageV1(run,image,()=>false)).toBe(reused?0:1);
  expect(calls.filter(row=>row.includes("detach")),`reused ${reused}`).toEqual(reused?[]:["/usr/bin/hdiutil detach /dev/disk4","/usr/bin/hdiutil detach -force /dev/disk4"]);
 }
});

test("a refusal that is neither busy nor a timeout keeps its own error at once",async()=>{
 const sleeps:number[]=[],run=async(program:string)=>{if(program==="/usr/sbin/diskutil")throw Error("Failed to mount the volume");return plist("/i/fixed.dmg",entity("/dev/disk4"));};
 await expect(attachNativeImageV1(run,"/i/m","/i/fixed.dmg",quick(sleeps))).rejects.toThrow("Failed to mount the volume");
 expect(sleeps).toEqual([]);
});

test("an empty or partial hdiutil inventory is transient: it is read again and a whole plist is used",async()=>{
 const image="/i/fixed.dmg";let reads=0;
 const run=async(program:string,args:readonly string[])=>{
  if(program==="/usr/bin/hdiutil"&&args[0]==="info"){reads++;return reads===1?"":reads===2?"<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>images</key><array><dict>":plist(image,entity("/dev/disk4")+entity("/dev/disk4s1","/Volumes/other"));}
  throw Error("unexpected "+program);
 };
 expect(await removeNativeImageSiblingVolumesV1(run,image)).toBe(false);
 expect(reads).toBe(3);
});

test("an inventory that stays empty ends in the typed bilingual refusal after the bounded attempts, never in a crash of the reader",async()=>{
 let reads=0;
 const run=async()=>{reads++;return"";};
 const error=await removeNativeImageSiblingVolumesV1(run,"/i/fixed.dmg").then(()=>undefined,failure=>failure);
 expect(error).toBeInstanceOf(NativeImageInventoryExhaustedErrorV1);
 const typed=error as NativeImageInventoryExhaustedErrorV1;
 expect(typed.attempts).toBe(reads);expect(reads).toBeGreaterThan(1);expect(reads).toBeLessThanOrEqual(8);
 expect(typed.texts.en).toContain("System image plist required");expect(typed.texts.de).toContain("Versuchen");
},30000);

test("the native attach and the fixed images of a worktree declare the same attempts, back-off, busy texts and retryable codes",async()=>{
 const fixed=(await import("../../../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🧬️schema/🔣️.json",{with:{type:"json"}})).default.definitions.Policy.const;
 const native=(await import("../../../🧬️schema/🔣️.json",{with:{type:"json"}})).default.definitions.ImageProtocol.const;
 expect({attempts:native.attachAttempts,backoff:native.attachBackoffMilliseconds,busy:native.attachBusyTexts,codes:native.attachRetryableCodes}).toEqual({attempts:fixed.maximumAttempts,backoff:fixed.backoffMilliseconds,busy:fixed.busyTexts,codes:fixed.retryableCodes});
});

test("a wedged StorageKit daemon attaches a UDRW image through hdiutil at once and refuses an ASIF image with the typed refusal that names the remedy",async()=>{
 const calls:string[]=[],run=async(program:string,args:readonly string[])=>{calls.push(program+" "+args.join(" "));return"ok";};
 expect(await attachNativeImageV1(run,"/i/m","/i/fixed.dmg",quick([],true,"wedged"))).toBe("ok");
 expect(calls).toEqual(["/usr/bin/hdiutil attach -nobrowse -owners on -mountpoint /i/m /i/fixed.dmg"]);
 const asif=join(root,"existing-wedged.dmg");writeFileSync(asif,"shdw");const refusal=await attachNativeImageV1(run,"/i/m",asif,quick([],true,"wedged")).then(()=>undefined,error=>error as Error);
 expect(String(refusal?.message)).toContain("sudo killall storagekitd");
 expect(calls).toHaveLength(1);
});

test("the StorageKit probe is one bounded call whose child is killed at the bound, and its verdict is remembered for the declared time",async()=>{
 const{probeStorageKitV1}=await import("../../🩺️storagekit/🟦️.ts");
 let at=0,calls=0;const cache=new Map(),signals:AbortSignal[]=[];
 const timers:(()=>void)[]=[],setTimer=(work:()=>void)=>{timers.push(work);return timers.length;};
 const hang=(_p:string,_a:readonly string[],signal?:AbortSignal)=>new Promise<string>(()=>{calls++;signals.push(signal!);});
 const first=probeStorageKitV1(hang,{now:()=>at,cache,setTimer,clearTimer:()=>{}});timers[0]!();
 expect(await first).toBe("wedged");expect(signals[0]!.aborted).toBe(true);
 expect(await probeStorageKitV1(hang,{now:()=>at,cache,setTimer,clearTimer:()=>{}})).toBe("wedged");expect(calls).toBe(1);
 at=61000;
 const answered=await probeStorageKitV1(async()=>"usage",{now:()=>at,cache,setTimer,clearTimer:()=>{}});
 expect(answered).toBe("healthy");
 at=61000+599999;expect(await probeStorageKitV1(async()=>{throw Error("never asked");},{now:()=>at,cache,setTimer,clearTimer:()=>{}})).toBe("healthy");
 expect(await probeStorageKitV1(async()=>{throw Error("exit 64");},{now:()=>at+2,cache:new Map(),setTimer,clearTimer:()=>{}}),"a tool that answers with an error is alive").toBe("healthy");
});

test("the watch notes a wedged daemon, resolves it when the daemon answers again, runs one probe at a time, and the warning window equals the Rust one",async()=>{
 const{createStorageKitWatchV1,STORAGEKIT_FAILURE_V1}=await import("../../🩺️storagekit/🟦️.ts");
 const seen:string[]=[];let verdict:"healthy"|"wedged"="wedged",release:(()=>void)|undefined;
 const watch=createStorageKitWatchV1({probe:()=>new Promise(done=>{release=()=>done(verdict);}),report:value=>seen.push(value)});
 const first=watch.tick(),second=await watch.tick();
 expect(second,"a probe already runs").toBeUndefined();release!();expect(await first).toBe("wedged");
 verdict="healthy";const third=watch.tick();release!();await third;
 expect(seen).toEqual(["wedged","healthy"]);
 const rust=(await Bun.file(fileURLToPath(new URL("../../../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/⚖️fleet/🦀️.rs",import.meta.url))).text());
 expect(rust).toContain(`("${STORAGEKIT_FAILURE_V1.kind}", "${STORAGEKIT_FAILURE_V1.kind}", ${String(STORAGEKIT_FAILURE_V1.warnMilliseconds).replace(/(\d)(?=(\d{3})+$)/gu,"$1_")})`);
});

test("every successful attach ensures the declared markers at the mount root, once per success, and a failed attach ensures none",async()=>{
 const marked:string[]=[],image="/i/fixed.dmg",ports={sleep:async()=>{},alive:()=>true,storageKit:async()=>"healthy" as const,markers:(at:string)=>{marked.push(at);}};
 const ok=async(program:string)=>{if(program==="/usr/sbin/diskutil")return "";throw Error("unexpected "+program);};
 await attachNativeImageV1(ok,"/i/m",image,ports);
 expect(marked).toEqual(["/i/m"]);
 const refused=async(program:string)=>{if(program==="/usr/sbin/diskutil")throw Error("Failed to mount the volume");return plist(image,entity("/dev/disk4"));};
 await expect(attachNativeImageV1(refused,"/i/n",image,ports)).rejects.toThrow("Failed to mount the volume");
 expect(marked).toEqual(["/i/m"]);
});

test("timeout retries use the real backing format rather than the fixed image filename",async()=>{const oracleRun=spawnSync("python3",["-I",join(import.meta.dir,"retry.py")],{input:JSON.stringify(retryCases),encoding:"utf8"});expect(oracleRun.status,oracleRun.stderr).toBe(0);const oracle=JSON.parse(oracleRun.stdout),deadline=new NativeImageAttachDeadlineErrorV1(90000);for(const row of retryCases){const directory=join(root,row.id),image=join(directory,"fixed.dmg"),calls:string[]=[];mkdirSync(directory);writeFileSync(image,row.header);const run=async(program:string,args:readonly string[])=>{calls.push(program+" "+args.join(" "));if(program==="/usr/sbin/diskutil"&&args[0]==="image"||program==="/usr/bin/hdiutil"&&args[0]==="attach")throw deadline;if(program==="/usr/bin/hdiutil"&&args[0]==="info")return plist(image,entity("/dev/disk4"));if(program==="/usr/bin/hdiutil"&&args[0]==="detach")return"";throw Error("unexpected command");};expect(nativeImageIsAsifV1(image),row.id).toBe(row.expected==="diskutil");await expect(attachNativeImageV1(run,join(directory,"m"),image,quick())).rejects.toThrow("attach-timeout");const actual=calls.filter(call=>call.startsWith("/usr/sbin/diskutil image attach")||call.startsWith("/usr/bin/hdiutil attach"));expect(actual.length,row.id).toBe(4);expect(actual.slice(1).every(call=>call.startsWith(row.expected==="diskutil"?"/usr/sbin/diskutil image attach":"/usr/bin/hdiutil attach")),row.id).toBe(true);expect(oracle[row.id],row.id).toBe(row.expected);}});

test("a wedged StorageKit refuses the ASIF fixed backing before hdiutil",async()=>{const image=join(root,"wedged-fixed.dmg"),calls:string[]=[];writeFileSync(image,"shdw");const run=async(program:string,args:readonly string[])=>{calls.push(program+" "+args.join(" "));return"";};await expect(attachNativeImageV1(run,join(root,"wedged-m"),image,quick([],true,"wedged"))).rejects.toThrow();expect(calls).toEqual([]);});

test.skipIf(process.platform!=="darwin")("an image that a cut-off cycle left attached but unmounted is mounted again by the next attach, with its files",async()=>{
 const image=join(root,"cut-off.dmg"),mount=join(root,"cut-off"),run=async(program:string,args:readonly string[])=>{const done=tool(program,[...args]);if(done.status!==0)throw Error(`${program} ${args.join(" ")}: ${done.stdout}${done.stderr}`);return done.stdout;};
 const rowOf=()=>(nativeImageInformationV1(tool("/usr/bin/hdiutil",["info","-plist"]).stdout).images as Record<string,unknown>[]).find(entry=>entry["image-path"]===image);
 try{
  expect(tool("/usr/bin/hdiutil",["create","-size","600m","-type","UDIF","-layout","GPTSPUD","-fs","Case-sensitive APFS","-volname","semio",image]).status).toBe(0);
  mkdirSync(mount);
  await attachNativeImageV1(run,mount,image);
  console.log(`trial-device ${(nativeImageInformationV1(tool("/usr/bin/hdiutil",["info","-plist"]).stdout).images as Record<string,unknown>[]).filter(entry=>entry["image-path"]===image).flatMap(entry=>entry["system-entities"] as Record<string,unknown>[]).map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value))} ${image}`);
  writeFileSync(join(mount,"kept"),"kept");
  const entities=rowOf()?.["system-entities"] as Record<string,unknown>[],whole=entities.map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value)),volume=entities.find(entry=>entry["mount-point"]===mount)?.["dev-entry"] as string|undefined;
  console.log(`trial-device ${whole} ${image}`);
  expect(volume).toBeDefined();expect(tool("/sbin/umount",[volume!]).status).toBe(0);
  expect(rowOf()).toBeDefined();expect(statSync(mount).dev).toBe(statSync(root).dev);
  await attachNativeImageV1(run,mount,image);
  console.log(`trial-device ${(nativeImageInformationV1(tool("/usr/bin/hdiutil",["info","-plist"]).stdout).images as Record<string,unknown>[]).filter(entry=>entry["image-path"]===image).flatMap(entry=>entry["system-entities"] as Record<string,unknown>[]).map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value))} ${image}`);
  expect(statSync(mount).dev).not.toBe(statSync(root).dev);
  expect(tool("/bin/cat",[join(mount,"kept")]).stdout).toBe("kept");
 }finally{
  const device=(rowOf()?.["system-entities"] as Record<string,unknown>[]|undefined)?.map(entry=>entry["dev-entry"] as string).find(value=>/^\/dev\/disk\d+$/u.test(value));
  if(device!==undefined)tool("/usr/bin/hdiutil",["detach","-force",device]);
 }
},240000);
