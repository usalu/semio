import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {closeSync,mkdirSync,openSync,readFileSync,renameSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir,userInfo} from "node:os";
import {basename} from "node:path";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 💿️ The authored limits of the host-wide disk tool guard. */
export const DISK_PROBE_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
export type DiskProbePolicyV1=typeof DISK_PROBE_POLICY_V1;

/** 🚫️ A disk tool call that did not run or did not finish: `busy` (another process holds the verb), `backoff` (the previous call stalled, no child is spawned until `retryAfterMs` passed), `timeout` (the child was killed), `failed`. */
export class DiskToolRefusedErrorV1 extends Error{
 readonly reason:"busy"|"backoff"|"timeout"|"failed";readonly retryAfterMs:number;
 constructor(verb:string,reason:"busy"|"backoff"|"timeout"|"failed",retryAfterMs=0,detail=""){super(`disk tool ${verb} ${reason}${detail?": "+detail:""}`);this.name="DiskToolRefusedErrorV1";this.reason=reason;this.retryAfterMs=retryAfterMs;}
}

/** 🔌️ The ports of the guard; every one defaults to the running machine. */
export type DiskProbePortsV1=Readonly<{directory?:string;now?:()=>number;spawn?:(program:string,args:readonly string[])=>ChildProcess;alive?:(pid:number)=>boolean;signal?:(pid:number,signal:NodeJS.Signals)=>void;policy?:DiskProbePolicyV1}>;
export type DiskToolOptionsV1=Readonly<{signal?:AbortSignal;waitMilliseconds?:number;timeoutMilliseconds?:number}>;

const livesV1=(pid:number):boolean=>{if(!Number.isSafeInteger(pid)||pid<=0)return false;try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const signalV1=(pid:number,name:NodeJS.Signals):void=>{try{process.kill(process.platform==="win32"?pid:-pid,name);}catch{try{process.kill(pid,name);}catch{}}};
const pauseV1=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

/** 📁️ The directory shared by every process of this user on this host: the lock and back-off files of the verbs live here. */
export function diskProbeDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const who=(()=>{try{return String(userInfo().uid>=0?userInfo().uid:userInfo().username);}catch{return "user";}})();
 return environment.SEMIO_DISK_PROBE_DIRECTORY??join(tmpdir(),"semio-disk-probe-"+who);
}

type LockV1=Readonly<{owner:number;child:number;atMs:number}>;
const readJsonV1=<T>(path:string):T|undefined=>{try{return JSON.parse(readFileSync(path,"utf8")) as T;}catch{return undefined;}};

type GuardV1=Readonly<{policy:DiskProbePolicyV1;now:()=>number;alive:(pid:number)=>boolean;send:(pid:number,signal:NodeJS.Signals)=>void;lockPath:string;backoffPath:string}>;
const guardOfV1=(verb:string,ports:DiskProbePortsV1):GuardV1=>{const directory=ports.directory??diskProbeDirectoryV1();mkdirSync(directory,{recursive:true,mode:0o700});return Object.freeze({policy:ports.policy??DISK_PROBE_POLICY_V1,now:ports.now??Date.now,alive:ports.alive??livesV1,send:ports.signal??signalV1,lockPath:join(directory,verb+".lock"),backoffPath:join(directory,verb+".backoff")});};
const backoffLeftV1=(guard:GuardV1):number=>{const state=readJsonV1<{untilMs:number;failures:number}>(guard.backoffPath);return state===undefined?0:Math.max(0,state.untilMs-guard.now());};
const stallV1=(guard:GuardV1):void=>{const failures=(readJsonV1<{failures:number}>(guard.backoffPath)?.failures??0)+1;try{writeFileSync(guard.backoffPath,JSON.stringify({untilMs:guard.now()+Math.min(guard.policy.backoffMaximumMilliseconds,guard.policy.backoffInitialMilliseconds*2**(failures-1)),failures}));}catch{}};
const healedV1=(guard:GuardV1):void=>{try{unlinkSync(guard.backoffPath);}catch{}};
const createLockV1=(guard:GuardV1):boolean=>{try{const handle=openSync(guard.lockPath,"wx",0o600);try{writeFileSync(handle,JSON.stringify({owner:process.pid,child:0,atMs:guard.now()}));}finally{closeSync(handle);}return true;}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;return false;}};
const claimLockV1=(guard:GuardV1):boolean=>{
 if(createLockV1(guard))return true;
 const lock=readJsonV1<LockV1>(guard.lockPath);
 if(lock!==undefined&&(lock.owner===process.pid?guard.now()-lock.atMs<guard.policy.timeoutMilliseconds*3:guard.alive(lock.owner)))return false;
 if(lock!==undefined&&lock.child>0&&guard.alive(lock.child)){guard.send(lock.child,"SIGKILL");return false;}
 try{const aside=guard.lockPath+"."+process.pid+"."+guard.now();renameSync(guard.lockPath,aside);unlinkSync(aside);}catch{}
 return createLockV1(guard);
};
const releaseLockV1=(guard:GuardV1):void=>{try{if(readJsonV1<LockV1>(guard.lockPath)?.owner===process.pid)unlinkSync(guard.lockPath);}catch{}};
const refuseLeftV1=(verb:string,guard:GuardV1):void=>{const left=backoffLeftV1(guard);if(left>0)throw new DiskToolRefusedErrorV1(verb,"backoff",left);};

/** 🔐️ Runs one disk tool call (`hdiutil`, `diskutil`, `ioreg`, ...) under the host-wide guard: at most one child per verb across all processes of the user (a lock file names the owner and the child; a lock whose owner and child are dead is taken over, a live orphaned child is killed first), no call while the back-off of a previous stalled call lasts (the back-off doubles from the initial to the maximum and ends with the first success), and a child that outlives the timeout or the abort is killed with its whole process group (SIGTERM, then SIGKILL after the grace); the lock is only released when the child has really exited, so a child stuck in the kernel keeps every other caller out instead of piling up. A refused call spawns nothing and throws `DiskToolRefusedErrorV1`.
 * @see ./🧬️schema/🔣️.json */
export async function runDiskToolV1(verb:string,program:string,args:readonly string[],options:DiskToolOptionsV1={},ports:DiskProbePortsV1={}):Promise<string>{
 const guard=guardOfV1(verb,ports),policy=guard.policy,deadline=guard.now()+(options.waitMilliseconds??0);
 let held=false;
 for(;;){
  refuseLeftV1(verb,guard);
  if(options.signal?.aborted)throw new DiskToolRefusedErrorV1(verb,"failed",0,"aborted");
  if(claimLockV1(guard)){held=true;break;}
  if(guard.now()>=deadline)throw new DiskToolRefusedErrorV1(verb,"busy",policy.pollMilliseconds);
  await pauseV1(policy.pollMilliseconds);
 }
 const send=guard.send,lockPath=guard.lockPath,now=guard.now,stall=()=>stallV1(guard),release=()=>{if(held){held=false;releaseLockV1(guard);}};
 let child:ChildProcess;
 try{refuseLeftV1(verb,guard);child=(ports.spawn??((command,list)=>spawn(command,[...list],{detached:process.platform!=="win32",stdio:["ignore","pipe","pipe"],windowsHide:true})))(program,args);}catch(error){release();if(error instanceof DiskToolRefusedErrorV1)throw error;stall();throw new DiskToolRefusedErrorV1(verb,"failed",0,String((error as Error).message));}
 const pid=child.pid??0;
 try{writeFileSync(lockPath,JSON.stringify({owner:process.pid,child:pid,atMs:now()}));}catch{}
 return await new Promise<string>((resolve,reject)=>{
  let output="",finished=false,exited=false,killed=false;
  const finish=(action:()=>void)=>{if(finished)return;finished=true;clearTimeout(timer);options.signal?.removeEventListener("abort",abort);action();};
  const kill=(reason:"timeout"|"failed")=>{
   if(killed)return;killed=true;stall();
   if(pid>0)send(pid,"SIGTERM");
   setTimeout(()=>{if(!exited&&pid>0)send(pid,"SIGKILL");},policy.graceMilliseconds).unref?.();
   finish(()=>reject(new DiskToolRefusedErrorV1(verb,reason,0,reason==="timeout"?`killed after ${options.timeoutMilliseconds??policy.timeoutMilliseconds} ms`:"aborted")));
  };
  const abort=()=>kill("failed"),timer=setTimeout(()=>kill("timeout"),options.timeoutMilliseconds??policy.timeoutMilliseconds);
  options.signal?.addEventListener("abort",abort,{once:true});
  child.stdout?.setEncoding("utf8");child.stdout?.on("data",(chunk:string)=>{if(output.length<policy.outputBytes)output+=chunk;});child.stderr?.resume();
  child.once("error",error=>{exited=true;release();if(!killed)stall();finish(()=>reject(new DiskToolRefusedErrorV1(verb,"failed",0,error.message)));});
  child.once("close",code=>{exited=true;release();finish(()=>{if(code===0){healedV1(guard);resolve(output);}else{stall();reject(new DiskToolRefusedErrorV1(verb,"failed",0,"exit "+code));}});});
 });
}

/** 🔐️ The blocking twin of `runDiskToolV1` for callers that cannot await: the same lock and back-off files, never waits for a busy verb (`undefined`), runs the child with a hard SIGKILL timeout (`spawnSync` kills the child and returns, so nothing outlives the call) and starts the back-off when the child stalled or failed. Answers the standard output, or `undefined` when refused, stalled or failed.
 * @see ./🧬️schema/🔣️.json */
export function runDiskToolSyncV1(verb:string,program:string,args:readonly string[],options:Readonly<{timeoutMilliseconds?:number;env?:Readonly<Record<string,string>>}>={},ports:DiskProbePortsV1={}):string|undefined{
 try{
  const guard=guardOfV1(verb,ports);
  if(backoffLeftV1(guard)>0||!claimLockV1(guard))return undefined;
  try{
   const row=spawnSync(program,[...args],{windowsHide:true,encoding:"utf8",timeout:options.timeoutMilliseconds??guard.policy.timeoutMilliseconds,killSignal:"SIGKILL",maxBuffer:guard.policy.outputBytes,...options.env?{env:options.env}:{}});
   if(row.status===0){healedV1(guard);return row.stdout;}
   stallV1(guard);return undefined;
  }finally{releaseLockV1(guard);}
 }catch{return undefined;}
}

/** 🚧️ Holds the host-wide slot of a verb around a call whose child another runner owns (the owned command runner, which already kills the child tree on its own timeout): waits up to `waitMilliseconds` for the slot, refuses while the back-off of a stall lasts, releases the slot when `body` settles and starts the back-off when `body` rejects with a stall (`stalled` answers true) or exceeds `timeoutMilliseconds`, in which case `abort` is signalled so the owner of the child kills it.
 * @see ./🧬️schema/🔣️.json */
export async function guardDiskToolV1<T>(verb:string,body:(signal:AbortSignal)=>Promise<T>,options:Readonly<{signal?:AbortSignal;waitMilliseconds?:number;timeoutMilliseconds?:number;stalled?:(error:unknown)=>boolean}>={},ports:DiskProbePortsV1={}):Promise<T>{
 const guard=guardOfV1(verb,ports),deadline=guard.now()+(options.waitMilliseconds??guard.policy.timeoutMilliseconds);
 for(;;){
  refuseLeftV1(verb,guard);
  if(options.signal?.aborted)throw new DiskToolRefusedErrorV1(verb,"failed",0,"aborted");
  if(claimLockV1(guard))break;
  if(guard.now()>=deadline)throw new DiskToolRefusedErrorV1(verb,"busy",guard.policy.pollMilliseconds);
  await pauseV1(guard.policy.pollMilliseconds);
 }
 const control=new AbortController(),forward=()=>control.abort(options.signal?.reason),limit=options.timeoutMilliseconds??guard.policy.timeoutMilliseconds;
 options.signal?.addEventListener("abort",forward,{once:true});
 let timedOut=false;const timer=setTimeout(()=>{timedOut=true;stallV1(guard);control.abort(new DiskToolRefusedErrorV1(verb,"timeout",0,`aborted after ${limit} ms`));},limit);
 const running=body(control.signal);
 const settled=running.then(()=>undefined,()=>undefined).finally(()=>{clearTimeout(timer);options.signal?.removeEventListener("abort",forward);releaseLockV1(guard);});
 try{const value=await Promise.race([running,new Promise<never>((_,reject)=>control.signal.addEventListener("abort",()=>reject(control.signal.reason),{once:true}))]);if(!timedOut)healedV1(guard);return value;}
 catch(error){if(!timedOut&&options.stalled?.(error)===true)stallV1(guard);throw error;}
 finally{void settled;}
}

/** 🖼️ Counts the attached disk images of the host without `hdiutil` (which blocks on `diskimagesiod`): the IORegistry records of the image device classes, read by one guarded `ioreg` per class at most every `imagesFreshMilliseconds` for the whole host (the answer is shared through a file); while the guard refuses or the tool fails the last answer younger than `imagesStaleMilliseconds` stands, else the count is unknown (`null`). Never throws, never waits.
 * @see ../📡️sampling/🍎️darwin/🦀️.rs (`attached_images`, the native twin) */
export async function readAttachedImagesV1(ports:DiskProbePortsV1={},run:(verb:string,program:string,args:readonly string[])=>Promise<string>=(verb,program,args)=>runDiskToolV1(verb,program,args,{},ports)):Promise<number|null>{
 const policy=ports.policy??DISK_PROBE_POLICY_V1,now=ports.now??Date.now,directory=ports.directory??diskProbeDirectoryV1(),path=join(directory,"attached-images.json");
 const cached=readJsonV1<{atMs:number;count:number}>(path),age=cached===undefined?Infinity:now()-cached.atMs;
 if(cached!==undefined&&age>=0&&age<policy.imagesFreshMilliseconds)return cached.count;
 try{
  let count=0;
  for(const name of policy.imageClasses)count+=((await run("ioreg",policy.imageProgram,["-r","-c",name,"-d","1"])).match(/^\+-o /gmu)??[]).length;
  try{mkdirSync(directory,{recursive:true,mode:0o700});const temporary=path+"."+process.pid;writeFileSync(temporary,JSON.stringify({atMs:now(),count}));renameSync(temporary,path);}catch{}
  return count;
 }catch{return cached!==undefined&&age>=0&&age<policy.imagesStaleMilliseconds?cached.count:null;}
}

/** 🔎️ The guarded verb and timeout of a command line (`hdiutil info`, `diskutil info`, `hdiutil detach`, ...), or `undefined` for every other command: the long mutating calls (create, convert, resize, attach) are not guarded by a short timeout, the attach has its own machine-wide admission. */
export function diskToolGuardOfV1(command:string,args:readonly string[],policy:DiskProbePolicyV1=DISK_PROBE_POLICY_V1):Readonly<{verb:string;timeoutMilliseconds:number}>|undefined{
 const verb=basename(command),timeout=(policy.guardedTimeoutMilliseconds as Readonly<Record<string,number>>)[args[0]??""];
 return (policy.guardedPrograms as readonly string[]).includes(verb)&&timeout!==undefined?Object.freeze({verb,timeoutMilliseconds:timeout}):undefined;
}
