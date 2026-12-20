import {spawnSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync,readlinkSync} from "node:fs";
import {join,sep} from "node:path";
import {tryLockSessionV1,type IncrementalLockPortV1} from "../../🧹️gc/🌱️incremental/🟦️.ts";

const lockNames=Object.freeze([".cargo-build-lock",".cargo-lock"]),depth=4,census=Object.freeze({timeoutMilliseconds:30000,maximumBuffer:1<<28});

/** 🛡️ What proves a running build holds a lane: a compiler holds Cargo's own build-directory lock below it, a live process has its working directory in it, or a live process has a file of it open. */
export type LaneBusyEvidenceV1=Readonly<{compilerLock:boolean;cwdInside:boolean;openInside:boolean}>;
/** 🔌️ What the probe reads, replaceable by tests: the compiler lock probe and the census of the files live processes hold. */
export type LaneBusyPortsV1=Readonly<{lock?:IncrementalLockPortV1;census?:(base:string)=>Readonly<{cwd:boolean;open:boolean}>}>;

/** 🛡️ Why a lane may not be removed, `undefined` when nothing holds it: any one proof suffices, because the lane marker of a launcher says nothing about a build another process tree runs (a detached `repo cargo`, a test runner, a native `cargo`) and a planned unit stays untouched for as long as its job waits. Pure and language-agnostic.
 * @see ./🧪️tests/🔣️.json */
export function laneBusyReasonV1(evidence:LaneBusyEvidenceV1):"compiler"|"cwd"|"open"|undefined{
 return evidence.compilerLock?"compiler":evidence.cwdInside?"cwd":evidence.openInside?"open":undefined;
}

/** 🔭️ The compiler lock files below a lane base, a bounded walk of `depth` levels that never follows links. */
export function laneCompilerLocksV1(base:string):string[]{
 const found:string[]=[];
 const walk=(directory:string,level:number):void=>{
  for(const name of lockNames)if(existsSync(join(directory,name)))found.push(join(directory,name));
  if(level>=depth)return;
  let entries;try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
  for(const entry of entries)if(entry.isDirectory()&&entry.name!=="build"&&entry.name!=="incremental"&&entry.name!=="deps")walk(join(directory,entry.name),level+1);
 };
 walk(base,0);
 return found;
}

const inside=(base:string,path:string):boolean=>path===base||path.startsWith(base+sep);

/** 👁️ The census of the live processes of this host that hold a path of `base` as working directory or open file (never this process): `/proc` on Linux, one `lsof` listing on macOS. Fails closed where it is unreadable (a lane is then kept), and counts nothing where the platform offers no census (Windows). */
export function laneProcessFilesV1(base:string):Readonly<{cwd:boolean;open:boolean}>{
 let cwd=false,open=false;
 if(process.platform==="linux"){
  let pids:string[];try{pids=readdirSync("/proc").filter(name=>/^[0-9]+$/u.test(name)&&Number(name)!==process.pid);}catch{return{cwd:false,open:true};}
  for(const pid of pids){
   try{if(inside(base,readlinkSync(join("/proc",pid,"cwd"))))cwd=true;}catch{}
   try{for(const fd of readdirSync(join("/proc",pid,"fd")))try{if(inside(base,readlinkSync(join("/proc",pid,"fd",fd))))open=true;}catch{}}catch{}
   try{for(const line of readFileSync(join("/proc",pid,"maps"),"utf8").split("\n")){const at=line.indexOf("/");if(at>=0&&inside(base,line.slice(at))){open=true;break;}}}catch{}
  }
  return{cwd,open};
 }
 if(process.platform!=="darwin")return{cwd:false,open:false};
 const run=spawnSync("lsof",["-nP","-w","-F","pfn"],{encoding:"utf8",timeout:census.timeoutMilliseconds,maxBuffer:census.maximumBuffer});
 if(run.error!==undefined||run.stdout===undefined||run.stdout==="")return{cwd:false,open:true};
 let pid=0,descriptor="";
 for(const line of run.stdout.split("\n")){
  const tag=line[0],value=line.slice(1);
  if(tag==="p")pid=Number(value);else if(tag==="f")descriptor=value;
  else if(tag==="n"&&pid!==process.pid&&inside(base,value))(descriptor==="cwd"?(cwd=true):(open=true));
 }
 return{cwd,open};
}

/** 🛡️ Whether a running build holds the lane at `base` and why: every compiler lock below it is probed without waiting (and released at once), then the census of the files live processes hold. Probed anew on every call, never cached; the one question every lane removal asks under its collection claim, so no orphan reaper, pool trim, space eviction, collector or reset can take a lane from a build, whichever collector planned the removal. */
export function laneHeldByBuildV1(base:string,ports:LaneBusyPortsV1={}):"compiler"|"cwd"|"open"|undefined{
 const lock=ports.lock??tryLockSessionV1;let compilerLock=false;
 for(const path of laneCompilerLocksV1(base)){const probe=lock(path);if(probe==="held"||probe==="unsupported"){compilerLock=true;break;}if(typeof probe==="object")probe.release();}
 const files=compilerLock?{cwd:false,open:false}:(ports.census??laneProcessFilesV1)(base);
 return laneBusyReasonV1({compilerLock,cwdInside:files.cwd,openInside:files.open});
}
