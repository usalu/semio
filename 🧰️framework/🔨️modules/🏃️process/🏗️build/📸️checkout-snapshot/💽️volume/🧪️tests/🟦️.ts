import{detachTestMountV1}from"../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import {expect,test} from "bun:test";
import {forgetStorageKitVerdictsV1} from "../../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🩺️storagekit/🟦️.ts";
import {spawnSync} from "node:child_process";
import {chmodSync,cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import {landOverlayBaseV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🏠️overlay-base/🟦️.ts";
import {landCloneTreeV1,landSpawnWaitV1,landUpdateTreeV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import type {LandOverlayVolumeStepV1} from "../🟦️.ts";
import {landEnsureOverlayVolumeV1,landMirroredPortsV1,landOverlayVolumeBaseNameV1,landOverlayVolumeMarkV1,landOverlayVolumeNextV1,landOverlayVolumeOfHomeV1,landOverlayVolumeOfV1,landOverlayVolumePathsV1,readLandOverlayVolumePolicyV1} from "../🟦️.ts";

const oracle=(...args:string[]):string=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),...args],{encoding:"utf8"});if(run.status!==0)throw Error(run.stderr);return run.stdout.trim();};
const scratch=(body:(directory:string)=>void|Promise<void>,parent:string=tmpdir())=>async()=>{const directory=realpathSync(mkdtempSync(join(parent,".land-volume-")));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const limits=readLandOverlayVolumePolicyV1();
const darwin=process.platform==="darwin";

test("the next step equals the independent python reading of the policy for every platform and every observed state",()=>{
 const rows=JSON.parse(oracle("plan")) as {platform:string;image:boolean;mounted:boolean;marked:boolean;next:LandOverlayVolumeStepV1}[];
 expect(rows.length).toBe(24);
 for(const row of rows)expect(landOverlayVolumeNextV1(row.platform,row,limits),JSON.stringify(row)).toBe(row.next);
 expect(rows.filter(row=>row.next==="none").map(row=>row.platform).every(platform=>platform!=="darwin")).toBe(true);
});

test("the policy is valid and a missing marker, a foreign base folder or an unknown platform are refused",()=>{
 expect(limits.markers.map(marker=>marker.path)).toEqual([".fseventsd/no_log",".metadata_never_index",".semio-overlay-volume"]);
 expect(()=>readLandOverlayVolumePolicyV1({...limits,markers:limits.markers.slice(0,2)})).toThrow();
 expect(()=>readLandOverlayVolumePolicyV1({...limits,bases:"x"})).toThrow();
 expect(()=>readLandOverlayVolumePolicyV1({...limits,platforms:["plan9"]})).toThrow();
 expect(()=>readLandOverlayVolumePolicyV1({...limits,texts:{...limits.texts,busy:{en:"only"}}})).toThrow();
});

test("the markers written below a volume root equal the independent python reading of the policy",scratch(directory=>{
 landOverlayVolumeMarkV1(directory,limits);
 const marked=JSON.parse(oracle("marked",directory)) as Record<string,boolean>;
 expect(Object.keys(marked).length).toBe(limits.markers.length);
 expect(Object.values(marked).every(Boolean)).toBe(true);
 expect(existsSync(join(directory,".fseventsd","no_log"))).toBe(true);
 expect(existsSync(join(directory,".metadata_never_index"))).toBe(true);
}));

test("repair preserves a verified existing marker while creating missing markers",scratch(directory=>{
 const marker=join(directory,".fseventsd","no_log");mkdirSync(join(directory,".fseventsd"));writeFileSync(marker,"");utimesSync(marker,1000000000,1000000000);
 const before=statSync(marker,{bigint:true});landOverlayVolumeMarkV1(directory,limits);const after=statSync(marker,{bigint:true});
 expect(after.ino).toBe(before.ino);expect(after.mtimeNs).toBe(before.mtimeNs);expect(Object.values(JSON.parse(oracle("marked",directory)) as Record<string,boolean>).every(Boolean)).toBe(true);
}));

test("overlay provisioning keeps an existing valid marker during a partial repair",scratch(home=>{
 const paths=landOverlayVolumePathsV1(home,limits),marker=join(paths.mount,".fseventsd","no_log"),notices:string[]=[];writeFileSync(paths.image,"");mkdirSync(join(paths.mount,".fseventsd"),{recursive:true});writeFileSync(marker,"");utimesSync(marker,1000000000,1000000000);const before=statSync(marker,{bigint:true});
 const run=(_command:string,args:readonly string[])=>args.includes("--help")?{status:0,output:""}:args[0]==="info"?{status:0,output:`<plist><dict><key>images</key><array><dict><key>image-path</key><string>${paths.image}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk99</string><key>mount-point</key><string>${paths.mount}</string></dict></array></dict></array></dict></plist>`}:{status:1,output:"busy"};
 const mount=landEnsureOverlayVolumeV1(home,{platform:"darwin",environment:{},run,deviceOf:path=>path===paths.mount?99:1,notice:line=>notices.push(line)},limits);expect(mount).toBe(paths.mount);expect(statSync(marker,{bigint:true}).mtimeNs).toBe(before.mtimeNs);expect(Object.values(JSON.parse(oracle("marked",paths.mount)) as Record<string,boolean>).every(Boolean)).toBe(true);expect(notices).toEqual([]);
}));

test.skipIf(process.platform==="win32"||process.getuid?.()===0)("an unwritable service folder on a mounted volume is not fatal: the volume stays in use, no remount is attempted and no notice is shown",scratch(home=>{
 const paths=landOverlayVolumePathsV1(home,limits),service=join(paths.mount,".fseventsd"),notices:string[]=[],commands:string[][]=[];writeFileSync(paths.image,"");mkdirSync(service,{recursive:true});chmodSync(service,0o555);
 try{
  const run=(_command:string,args:readonly string[])=>{commands.push([...args]);return args.includes("--help")?{status:0,output:""}:{status:1,output:"busy"};};
  const mount=landEnsureOverlayVolumeV1(home,{platform:"darwin",environment:{},run,deviceOf:path=>path===paths.mount?99:1,notice:line=>notices.push(line)},limits);
  expect(mount).toBe(paths.mount);expect(notices).toEqual([]);expect(commands.some(args=>args[0]==="detach"||args[0]==="unmount")).toBe(false);
  expect(landOverlayVolumeMarkV1(paths.mount,limits)).toEqual([".fseventsd/no_log"]);expect(existsSync(join(paths.mount,limits.identity))).toBe(true);
 }finally{chmodSync(service,0o755);}
}));

const simulate=(home:string,image:boolean,persisted:boolean)=>{
 const paths=landOverlayVolumePathsV1(home,limits),commands:string[]=[];
 let mounted=false;
 if(image)writeFileSync(paths.image,"");
 if(persisted){landOverlayVolumeMarkV1(join(home,"disk"),limits);}
 const run=(command:string,args:readonly string[])=>{
  if(args.includes("--help"))return {status:0,output:""};
  if(args[0]==="info")return {status:0,output:`<plist><dict><key>images</key><array><dict><key>image-path</key><string>${paths.image}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk99</string><key>mount-point</key><string>${paths.mount}</string></dict></array></dict></array></dict></plist>`};
  const name=args[0]==="detach"||args[0]==="create"?args[0]:args[1]!;
  commands.push(name);
  if(name==="create")writeFileSync(paths.image,"");
  if(name==="attach"){mounted=true;mkdirSync(paths.mount,{recursive:true});cpSync(join(home,"disk"),paths.mount,{recursive:true});}
  if(name==="detach"){mounted=false;cpSync(paths.mount,join(home,"disk"),{recursive:true});rmSync(paths.mount,{recursive:true,force:true});}
  return {status:0,output:""};
 };
 mkdirSync(join(home,"disk"),{recursive:true});
 const notices:string[]=[];
 const mount=landEnsureOverlayVolumeV1(home,{platform:"darwin",environment:{},run,deviceOf:path=>path===paths.mount&&mounted?99:1,notice:line=>notices.push(line)},limits);
 return {commands,mount,notices,paths};
};

test("mounting runs exactly the command sequence of the independent python simulation for a new, an unmounted and a ready volume",scratch(directory=>{
 const rows=JSON.parse(oracle("sequence")) as {image:boolean;persisted:boolean;commands:string[]}[];
 expect(rows.length).toBe(3);
 rows.forEach((row,index)=>{
  const home=join(directory,"h"+index);mkdirSync(home);
  const done=simulate(home,row.image,row.persisted);
  expect(done.commands).toEqual(row.commands);
  expect(done.mount).toBe(landOverlayVolumePathsV1(home,limits).mount);
  expect(done.notices).toEqual([]);
  expect(Object.values(JSON.parse(oracle("marked",done.mount!)) as Record<string,boolean>).every(Boolean)).toBe(true);
 });
}));

test("a failing command, a switched-off volume and a platform without a volume leave the overlays where they are, with one bilingual notice for the failure",scratch(directory=>{
 const notices:string[]=[];
 const failing=landEnsureOverlayVolumeV1(directory,{platform:"darwin",environment:{},run:()=>({status:1,output:"no space"}),deviceOf:()=>1,notice:line=>notices.push(line)},limits);
 expect(failing).toBeUndefined();
 expect(notices.length).toBe(1);
 expect(notices[0]).toContain("The overlay volume is unavailable");
 expect(notices[0]).toContain("Das Overlay-Volume ist nicht verfügbar");
 expect(notices[0]).toContain("no space");
 const calls:string[]=[];
 const run=(command:string)=>{calls.push(command);return {status:0,output:""};};
 expect(landEnsureOverlayVolumeV1(directory,{platform:"darwin",environment:{[limits.variable]:limits.off},run},limits)).toBeUndefined();
 for(const platform of ["linux","win32"])expect(landEnsureOverlayVolumeV1(directory,{platform,environment:{},run},limits)).toBeUndefined();
 expect(calls).toEqual([]);
}));

test("a wedged StorageKit keeps the overlays on the boot volume with one bilingual notice instead of refusing, and never runs the attach",scratch(directory=>{
 forgetStorageKitVerdictsV1();
 const paths=landOverlayVolumePathsV1(directory,limits),calls:string[]=[],notices:string[]=[];
 writeFileSync(paths.image,"");
 const run=(_command:string,args:readonly string[])=>{calls.push(args.join(" "));return args.includes("--help")?{status:null,output:""}:{status:0,output:""};};
 try{
  expect(landEnsureOverlayVolumeV1(directory,{platform:"darwin",environment:{},run,deviceOf:()=>1,notice:line=>notices.push(line)},limits)).toBeUndefined();
  expect(calls.some(call=>call.includes("attach")&&!call.includes("--help"))).toBe(false);
  expect(notices.length).toBe(1);
  expect(notices[0]).toContain("The overlay volume is unavailable");
  expect(notices[0]).toContain("storagekit-wedged");
  expect(notices[0]).toContain("Das Overlay-Volume ist nicht verfügbar");
 }finally{forgetStorageKitVerdictsV1();}
}));

test("a lock held by a dead process is taken over and one held by a live process is waited for, then refused in both languages",scratch(directory=>{
 const paths=landOverlayVolumePathsV1(directory,limits);
 mkdirSync(paths.lock);writeFileSync(join(paths.lock,"pid"),"4242");
 const calls:string[]=[],notices:string[]=[];let clock=0;
 const ports={platform:"darwin",environment:{},deviceOf:()=>1,notice:(line:string)=>notices.push(line),now:()=>clock,sleep:(milliseconds:number)=>{clock+=milliseconds;},run:(_command:string,args:readonly string[])=>{calls.push(args[0]==="create"?"create":args[1]??args[0]!);return {status:1,output:"stop"};}};
 landEnsureOverlayVolumeV1(directory,{...ports,alive:()=>false},limits);
 expect(calls).toEqual(["create"]);
 expect(existsSync(paths.lock)).toBe(false);
 mkdirSync(paths.lock);writeFileSync(join(paths.lock,"pid"),"4242");
 calls.length=0;notices.length=0;
 expect(landEnsureOverlayVolumeV1(directory,{...ports,alive:()=>true,pid:1},limits)).toBeUndefined();
 expect(calls).toEqual([]);
 expect(clock).toBeGreaterThan(limits.wait.lockMilliseconds);
 expect(notices[0]).toContain("busy");
}));

test("the overlay base lies on the volume below the bases folder with the name the python oracle computes, per checkout and per chosen cache, and stays unchanged without a volume",()=>{
 for(const [root,chosen] of [["/r",undefined],["/Users/someone/Documents/semio",undefined],["/r","/x"]] as const){
  const base=landOverlayBaseV1(root,chosen===undefined?{}:{SEMIO_LAND_CACHE:chosen},"/h",()=>1,()=>"/Users/someone/.lv");
  expect(base).toBe(join("/Users/someone/.lv","o",oracle("base",root,chosen??"-")));
  expect(landOverlayVolumeBaseNameV1(root,chosen)).toBe(oracle("base",root,chosen??"-"));
 }
 expect(landOverlayBaseV1("/r",{},"/h",()=>1,()=>undefined)).toBe(join("/h",".l",oracle("base","/r","-")));
 expect(landOverlayBaseV1("/r",{SEMIO_LAND_CACHE:"/x"},"/h",()=>1,()=>undefined).startsWith(join("/x","o"))).toBe(true);
 expect(landOverlayVolumeOfHomeV1("/home/that/does/not/exist")).toBeUndefined();
});

const write=(root:string,path:string,text:string)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);};
const ports=(calls:string[])=>({
 clone:async(source:string,target:string)=>{calls.push("clone "+source);mkdirSync(join(target,".."),{recursive:true});await landCloneTreeV1(source,target);},
 update:async(source:string,target:string)=>{calls.push("update "+source);await landUpdateTreeV1(source,target);},
 spawn:(command:string,args:readonly string[],options:Readonly<{signal?:AbortSignal}>)=>landSpawnWaitV1(command,args.map(argument=>argument==="-pcR"?"-pR":argument),options)
});

test("overlays cloned through the mirror equal the live tree by the python digest, follow live edits, additions and removals, and never read the live tree twice for one clone",scratch(async directory=>{
 const root=join(directory,"live"),mount=join(directory,"vol");
 write(root,"🧰️framework/a/x.txt","one");write(root,"🧰️framework/b/y.txt","two");write(mount,limits.identity,"1\n");
 const calls:string[]=[],{clone,update}=landMirroredPortsV1(root,join(mount,"o","ab12","lane"),ports(calls),limits);
 await clone(join(root,"🧰️framework"),join(mount,"o","ab12","one"));
 expect(oracle("digest",join(mount,"o","ab12","one"))).toBe(oracle("digest",join(root,"🧰️framework")));
 const mirror=join(mount,limits.mirror+landOverlayVolumeBaseNameV1(root,undefined),"🧰️framework");
 expect(oracle("digest",mirror)).toBe(oracle("digest",join(root,"🧰️framework")));
 expect(statSync(join(mirror,"a","x.txt")).mtimeMs).toBe(statSync(join(root,"🧰️framework","a","x.txt")).mtimeMs);
 write(root,"🧰️framework/a/x.txt","changed!");write(root,"🧰️framework/c/z.txt","new");unlinkSync(join(root,"🧰️framework","b","y.txt"));
 await clone(join(root,"🧰️framework"),join(mount,"o","ab12","two"));
 expect(oracle("digest",join(mount,"o","ab12","two"))).toBe(oracle("digest",join(root,"🧰️framework")));
 expect(oracle("digest",join(mount,"o","ab12","one"))).not.toBe(oracle("digest",join(root,"🧰️framework")));
 write(root,"🧰️framework/c/z.txt","newer and longer");
 await update(join(root,"🧰️framework"),join(mount,"o","ab12","one"));
 expect(oracle("digest",join(mount,"o","ab12","one"))).toBe(oracle("digest",join(root,"🧰️framework")));
 expect(calls.filter(call=>call.startsWith("clone ")).every(call=>call.startsWith("clone "+mirror))).toBe(true);
}));

test("a clone passes through unchanged when the overlay is not on the volume or the folder is outside the checkout, and a busy mirror lock is refused in both languages",scratch(async directory=>{
 const root=join(directory,"live"),outside=join(directory,"outside");
 write(root,"f/x.txt","one");write(outside,"g/y.txt","two");
 const calls:string[]=[],plain=landMirroredPortsV1(root,join(directory,"plain","lane"),ports(calls),{...limits,identity:".absent-volume-identity"});
 await plain.clone(join(root,"f"),join(directory,"p1"));
 expect(calls).toEqual(["clone "+join(root,"f")]);
 const mount=join(directory,"vol");write(mount,limits.identity,"1\n");
 const mirrored=landMirroredPortsV1(root,join(mount,"o","ab12","lane"),ports(calls),limits);
 calls.length=0;
 await mirrored.clone(join(outside,"g"),join(directory,"p2"));
 expect(calls).toEqual(["clone "+join(outside,"g")]);
 const name=join(mount,limits.mirror+landOverlayVolumeBaseNameV1(root,undefined)+".lock");
 mkdirSync(name,{recursive:true});writeFileSync(join(name,"pid"),"4242");
 let clock=0;const realNow=Date.now;Date.now=()=>clock;
 try{
  const waiting=landMirroredPortsV1(root,join(mount,"o","ab12","lane"),{...ports(calls),alive:()=>true,sleep:async(milliseconds:number)=>{clock+=milliseconds*1000;}},limits);
  await expect(waiting.clone(join(root,"f"),join(directory,"p3"))).rejects.toThrow(/busy for too long.*zu lange belegt/su);
 }finally{Date.now=realNow;}
}));

test.skipIf(!darwin)("a real volume is created, mounted invisible, marked, off Spotlight and on its own device, a second call costs nothing, and overlays cloned on it share the volume device",scratch(async directory=>{
 const quiet:string[]=[];
 const mount=landEnsureOverlayVolumeV1(directory,{notice:line=>quiet.push(line)},limits);
 try{
  expect(quiet).toEqual([]);
  expect(mount).toBe(landOverlayVolumePathsV1(directory,limits).mount);
  const marked=JSON.parse(oracle("marked",mount!)) as Record<string,boolean>;
  expect(Object.values(marked).every(Boolean)).toBe(true);
  expect(statSync(mount!).uid).toBe(process.getuid!());
  const placement=JSON.parse(oracle("placement",mount!,directory)) as Record<string,boolean>;
  expect(placement).toEqual({otherDevice:true,mounted:true,nobrowse:true,apfs:true,spotlightOff:true});
  const started=Date.now();
  expect(landEnsureOverlayVolumeV1(directory,{notice:line=>quiet.push(line)},limits)).toBe(mount);
  expect(Date.now()-started).toBeLessThan(2000);
  expect(landOverlayVolumeOfV1(join(mount!,"o","ab12","lane"),limits)).toBe(mount);
  const root=join(directory,"live");write(root,"🧰️framework/a/x.txt","one");
  const overlay=join(mount!,"o","ab12","lane"),{clone}=landMirroredPortsV1(root,overlay,{clone:landCloneTreeV1,update:landUpdateTreeV1,spawn:landSpawnWaitV1},limits);
  await clone(join(root,"🧰️framework"),join(overlay,"🧰️framework"));
  expect(statSync(join(overlay,"🧰️framework")).dev).toBe(statSync(mount!).dev);
  expect(statSync(join(overlay,"🧰️framework")).dev).not.toBe(statSync(root).dev);
  expect(oracle("digest",join(overlay,"🧰️framework"))).toBe(oracle("digest",join(root,"🧰️framework")));
  expect(readFileSync(join(overlay,"🧰️framework","a","x.txt"),"utf8")).toBe("one");
 }finally{
  if(mount!==undefined)for(let attempt=0;attempt<10&&detachTestMountV1(mount,attempt>=5).status!==0;attempt++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,1000);
 }
},homedir()),180000);
