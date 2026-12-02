/** 🛡️ Contract: no collector of the Rust image removes anything below a profile a compiler is active in, whoever launched the compiler (a native `cargo` holding Cargo's own build-directory lock, a build lease, a lane marker): one question answers it for units, temporary files, incremental sessions, component runs and target directories, and a collection under maximum pressure during an active native build removes nothing that build could use, while the same collection after the build ended reclaims it.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative,resolve,sep} from "node:path";
import {lanePathsV1} from "../../../🧵️lane/🟦️.ts";
import {collectRustImageV1} from "../../♻️auto-reclaim/🟦️.ts";
import {UNIT_POLICY_V1 as policy,unitProfilesV1} from "../../🧱️units/🟦️.ts";
import {activeCompilerProfilesV1,compilerActiveAboveV1,compilerActiveInLaneV1,compilersActiveV1} from "../🟦️.ts";

const hour=3600000,checkout=resolve(import.meta.dir).split(sep+"🧰️framework")[0]!,posix=["darwin","linux"].includes(process.platform);
const workspace=(prefix:string):Readonly<{root:string;store:string}>=>{
 for(const base of [tmpdir(),"/tmp"]){
  if(!existsSync(base)||!relative(checkout,realpathSync(base)).startsWith(".."))continue;
  const root=mkdtempSync(join(realpathSync(base),prefix)),store=join(root,".cache/b/r/m");mkdirSync(store,{recursive:true});mkdirSync(join(root,".cache/b/l/m/data"),{recursive:true});return Object.freeze({root,store});
 }
 throw Error("No temporary directory outside the checkout exists for a private test workspace");
};
const age=(path:string,hours:number)=>{const when=(Date.now()-hours*hour)/1000;utimesSync(path,when,when);};
const unit=(store:string,lane:string,crate:string,hash:string,hours:number):string=>{
 const path=join(store,"u/l",lane,"b/debug/build",crate,hash);mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
 writeFileSync(join(path,"fingerprint","invoked.timestamp"),"x");writeFileSync(join(path,".lock"),"");writeFileSync(join(path,"out","lib.rlib"),Buffer.alloc(4096,1));
 for(const target of[join(path,"out","lib.rlib"),join(path,"fingerprint","invoked.timestamp"),join(path,"fingerprint"),join(path,"out"),join(path,".lock"),path])age(target,hours);
 return path;
};
const session=(store:string,lane:string,hours:number):string=>{
 const path=join(store,"u/l",lane,"b/debug/incremental/serde-abc/s-1abc-def-working");mkdirSync(path,{recursive:true});writeFileSync(join(path,"data"),Buffer.alloc(4096,2));
 const key=join(store,"u/l",lane,"b/debug/incremental/serde-abc/s-1abc-def.lock");writeFileSync(key,"");for(const target of[join(path,"data"),path,key])age(target,hours);return path;
};
const temporary=(store:string,lane:string,hours:number):string=>{
 const root=join(store,"u"),paths=lanePathsV1(root,lane);mkdirSync(paths.temporaries,{recursive:true});const file=join(paths.temporaries,"rustc-1","codegen.o");mkdirSync(join(paths.temporaries,"rustc-1"),{recursive:true});writeFileSync(file,Buffer.alloc(4096,3));age(file,hours);return file;
};
async function holdNative(store:string,lane:string):Promise<()=>Promise<void>>{
 const profile=unitProfilesV1(store).find(row=>relative(store,row.profileDirectory).split(sep).join("/")===`u/l/${lane}/b/debug`)!;
 const lock=join(profile.profileDirectory,policy.compilerLocks[0]!),child=Bun.spawn(["python3","-I","-c","import fcntl,sys,time;f=open(sys.argv[1],'a');fcntl.flock(f,fcntl.LOCK_SH);print('locked',flush=True);time.sleep(120)",lock],{stdout:"pipe"});
 await child.stdout.getReader().read();return async()=>{child.kill();await child.exited;};
}
const collect=(store:string)=>collectRustImageV1(store,{dryRun:false,language:"en",demandBytes:10**12,quotaBytes:0,unitBudgetBytes:0,measure:()=>({volumeBytes:10**13,freeBytes:0}),control:()=>({}),write:()=>{}});

test.skipIf(!posix)("the guard names exactly the profiles a native compiler holds, per lane, per path and for the store, and lets go of every probe",async()=>{
 const ws=workspace("compilers-guard-");
 try{
  unit(ws.store,"d","serde","a1",300);unit(ws.store,"q1","serde","a1",300);
  for(const lane of["d","q1"])writeFileSync(join(ws.store,"u/l",lane,"b/debug",policy.compilerLocks[0]!),"");
  expect(compilersActiveV1(ws.store)).toBe(false);
  const stop=await holdNative(ws.store,"d");
  try{
   expect(activeCompilerProfilesV1(ws.store).map(row=>relative(ws.store,row.profileDirectory).split(sep).join("/"))).toEqual(["u/l/d/b/debug"]);
   expect(compilersActiveV1(ws.store)).toBe(true);
   expect(compilerActiveInLaneV1(ws.store,"d")).toBe(true);
   expect(compilerActiveInLaneV1(ws.store,"q1")).toBe(false);
   expect(compilerActiveAboveV1(ws.store,join(ws.store,"u/l/d/b/debug/incremental/x/s-1"))).toBe(true);
   expect(compilerActiveAboveV1(ws.store,join(ws.store,"u/l/q1/b/debug/incremental/x/s-1"))).toBe(false);
  }finally{await stop();}
  expect(compilersActiveV1(ws.store),"the probe released every lock it took and the build ended").toBe(false);
 }finally{rmSync(ws.root,{recursive:true,force:true});}
},60000);

test.skipIf(!posix)("a collection under maximum pressure during an active native build removes nothing of its profile (units, sessions, temporary files), keeps every other lane collectable, and after the build reclaims it",async()=>{
 const ws=workspace("compilers-gc-");
 try{
  const busy=unit(ws.store,"d","indexmap","a1",300),busyNewer=unit(ws.store,"d","indexmap","b2",100),idle=unit(ws.store,"q1","indexmap","a1",300);
  unit(ws.store,"d","indexmap","c3",50);unit(ws.store,"q1","indexmap","b2",100);unit(ws.store,"q1","indexmap","c3",50);
  for(const lane of["d","q1"])writeFileSync(join(ws.store,"u/l",lane,"b/debug",policy.compilerLocks[0]!),"");
  unit(ws.store,"q2","serde","a1",1);writeFileSync(join(ws.store,"u/l/q2/b/debug",policy.compilerLocks[0]!),"");
  const busySession=session(ws.store,"d",300),idleSession=session(ws.store,"q1",300),busyTemporary=temporary(ws.store,"q2",1),idleTemporary=temporary(ws.store,"q1",1);
  const stop=await holdNative(ws.store,"d"),stopOther=await holdNative(ws.store,"q2");
  try{
   await collect(ws.store);
   for(const path of[busy,busyNewer,busySession])expect(existsSync(path),path+" belongs to an active build and stays").toBe(true);
   expect(existsSync(idle),"the idle lane is collected").toBe(false);
   expect(existsSync(idleSession),"the idle lane session is collected").toBe(false);
   expect(existsSync(idleTemporary),"the idle lane temporary file is collected").toBe(false);
   expect(existsSync(busyTemporary),"the temporary file of a lane a build compiles in is not collected").toBe(true);
  }finally{await stop();await stopOther();}
  await collect(ws.store);
  expect(existsSync(busyTemporary),"after the build the temporary file is reclaimed").toBe(false);
  expect(existsSync(busy),"after the build the old unit is reclaimed").toBe(false);
  expect(existsSync(busySession),"after the build the old session is reclaimed").toBe(false);
 }finally{rmSync(ws.root,{recursive:true,force:true});}
},120000);

test.skipIf(!posix)("component runs are kept while any compiler is active below the store and collected after it",async()=>{
 const ws=workspace("compilers-runs-");
 try{
  unit(ws.store,"d","serde","a1",1);writeFileSync(join(ws.store,"u/l/d/b/debug",policy.compilerLocks[0]!),"");
  const lines:string[]=[],stop=await holdNative(ws.store,"d");
  try{await collectRustImageV1(ws.store,{dryRun:false,language:"en",demandBytes:10**12,quotaBytes:0,unitBudgetBytes:0,measure:()=>({volumeBytes:10**13,freeBytes:0}),control:()=>({}),write:line=>{lines.push(line);}});}finally{await stop();}
  expect(lines.some(line=>line.includes("component runs kept: a compiler is running"))).toBe(true);
  lines.length=0;
  await collectRustImageV1(ws.store,{dryRun:false,language:"en",demandBytes:10**12,quotaBytes:0,unitBudgetBytes:0,measure:()=>({volumeBytes:10**13,freeBytes:0}),control:()=>({}),write:line=>{lines.push(line);}});
  expect(lines.some(line=>line.includes("component runs kept"))).toBe(false);
 }finally{rmSync(ws.root,{recursive:true,force:true});}
},60000);
