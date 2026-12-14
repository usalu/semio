import {planCompileUnitsV1,readCompileUnitsHostV1,type CompileUnitsHostV1} from "../../../🏗️build/🎟️capacity/🧮️units/🟦️.ts";
import {holdPhysicalGrowthV1} from "../../../🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-worker/🟦️.ts";
import {newHostCapacityIdV1} from "../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {createJobserverV1,defaultJobserverStyleV1,jobserverAuthFromEnvironmentV1,jobserverMakeflagsV1,localCargoJobserverTokensV1,retireJobserverV1,type JobserverRetirementWarningV1,type JobserverStyleV1,type JobserverV1} from "../🎰️jobserver/🟦️.ts";
import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

/** 🌱️ How a nested Cargo build follows the capacity its enclosing grant can carry: the grant of a script command is sized for the script (one job), not for the compiles it starts, and Cargo's `-j` cannot change while it runs. The build therefore runs on a jobserver (a fifo, a named semaphore on Windows) whose tokens follow bookings the capacity broker grants and revokes while it runs; the broker, not this module, decides the fair share.
 * @see ./🧪️tests/🔣️.json */
export type GrowthStepV1=Readonly<{extraJobs:number;megabytes:number;floorMegabytes:number}>;

/** 🧮️ The next booking to ask for: the jobs wanted above the ones already running (`granted` of the enclosing grant plus `booked` ones), each at `unitMegabytes`, at least one job's memory or nothing. */
export function growthStepV1(input:Readonly<{granted:number;booked:number;target:number;unitMegabytes:number}>):GrowthStepV1{
 const extra=Math.max(0,Math.floor(input.target)-Math.floor(input.granted)-Math.floor(input.booked)),unit=Math.max(1,Math.ceil(input.unitMegabytes));
 return Object.freeze({extraJobs:extra,megabytes:extra*unit,floorMegabytes:extra>0?unit:0});
}

/** 🔻️ How many of the newest bookings to give back so the jobs fit `target` again (the enclosing grant's own jobs are never given back): the bookings are `jobs` per booking, oldest first. */
export function growthReleaseCountV1(input:Readonly<{granted:number;bookings:readonly number[];target:number}>):number{
 let total=input.granted+input.bookings.reduce((sum,jobs)=>sum+jobs,0),count=0;
 for(let index=input.bookings.length-1;index>=0&&total>Math.max(input.target,input.granted);index--){total-=input.bookings[index]!;count++;}
 return count;
}

/** 🔌️ The effects of one growth controller. */
export type GrowthPortsV1=Readonly<{
  granted:number;unitMegabytes:()=>number;
  target:(jobs:number)=>Promise<number>;
  hold:(request:Readonly<{id:string;megabytes:number;floorMegabytes:number;waitMilliseconds:number;signal:AbortSignal}>)=>Promise<Readonly<{granted:true;megabytes:number;release:()=>void;revoked:AbortSignal}|{granted:false;reason:string}>>;
  resize:(tokens:number)=>void;
  sleep:(milliseconds:number,signal:AbortSignal)=>Promise<void>;
  intervalMilliseconds:number;waitMilliseconds:number;refusedBackoffMilliseconds:number;
  report?:(line:string)=>void;maximumFailures?:number;disabledCooldownMilliseconds?:number;
}>;

/** 🛑️ How many growth steps in a row may fail before growth is switched off for a cooldown: a worker of an older installed Repo executable exits with a generic code where this controller expects the typed contract mismatch, and retrying it for hours leaves the build on its granted jobs while spawning a worker per attempt.
 * @see ./🧪️tests/🔣️.json `failures` */
export const GROWTH_MAXIMUM_FAILURES_V1=3;

/** ⏳️ How long growth rests after it was switched off by repeated failures before it tries again: the cause (a wedged StorageKit daemon, a worker of an older executable) may be gone, so the switch-off expires and never latches for the rest of the build. */
export const GROWTH_DISABLED_COOLDOWN_MILLISECONDS_V1=300000;

/** 🌱️ Keeps the pool at the granted jobs plus the live bookings and asks the broker for more while the host can carry more; a revoked booking takes its tokens back. Returns when `signal` aborts, after every booking is released. */
export async function runGrowthV1(ports:GrowthPortsV1,signal:AbortSignal):Promise<void>{
 const bookings:{jobs:number;release:()=>void}[]=[];
 const jobs=():number=>ports.granted+bookings.reduce((sum,row)=>sum+row.jobs,0);
 const maximum=Math.max(1,Math.floor(ports.maximumFailures??GROWTH_MAXIMUM_FAILURES_V1));
 const cooldown=Math.max(0,ports.disabledCooldownMilliseconds??GROWTH_DISABLED_COOLDOWN_MILLISECONDS_V1);
 let failures=0;
 try{
  while(!signal.aborted){
   let wait=ports.intervalMilliseconds;
   try{
    const target=await ports.target(jobs()),give=growthReleaseCountV1({granted:ports.granted,bookings:bookings.map(row=>row.jobs),target});
    for(let index=0;index<give;index++){bookings.pop()!.release();}
    if(give>0)ports.resize(jobs());
    const step=growthStepV1({granted:ports.granted,booked:jobs()-ports.granted,target,unitMegabytes:ports.unitMegabytes()});
    if(step.extraJobs>0&&!signal.aborted){
     const held=await ports.hold({id:newHostCapacityIdV1(),megabytes:step.megabytes,floorMegabytes:step.floorMegabytes,waitMilliseconds:ports.waitMilliseconds,signal});
     if(held.granted){
      const unit=Math.max(1,Math.ceil(ports.unitMegabytes())),count=Math.max(1,Math.floor(held.megabytes/unit)),row={jobs:count,release:held.release};
      bookings.push(row);ports.resize(jobs());ports.report?.(`[native-build] compiler jobs ${jobs()} (+${count} booked) / Compiler-Jobs ${jobs()} (+${count} gebucht)`);
      held.revoked.addEventListener("abort",()=>{const at=bookings.indexOf(row);if(at<0)return;bookings.splice(at,1);try{row.release();}catch{}try{ports.resize(jobs());}catch{}ports.report?.(`[native-build] compiler jobs ${jobs()} (booking revoked) / Compiler-Jobs ${jobs()} (Buchung entzogen)`);},{once:true});
     }else if(held.reason==="contract-mismatch"){if(bookings.length)ports.resize(ports.granted);for(const row of bookings.splice(0))try{row.release();}catch{}ports.report?.("[native-build] growth disabled: capacity contract mismatch / Wachstum deaktiviert: Kapazitätsvertrag stimmt nicht überein");break;}else wait=ports.refusedBackoffMilliseconds;
    }
   failures=0;
   }catch(error){
    if(signal.aborted)break;
    ports.report?.(`[native-build] growth step failed: ${(error as Error).message}`);
    if(++failures>=maximum){
     if(bookings.length)ports.resize(ports.granted);
     for(const row of bookings.splice(0))try{row.release();}catch{}
     ports.report?.(`[native-build] growth disabled: ${failures} failed steps in a row / Wachstum deaktiviert: ${failures} fehlgeschlagene Schritte in Folge`);
     failures=0;wait=cooldown;
    }else wait=ports.refusedBackoffMilliseconds;
   }
   await ports.sleep(wait,signal).catch(()=>undefined);
  }
 }finally{for(const row of bookings.splice(0))try{row.release();}catch{}}
}

/** 🏁️ A Cargo build's job pool: the jobserver, the environment that hands it to Cargo (and no `CARGO_BUILD_JOBS`, which would make Cargo ignore it) and the controller that sizes it. */
export type CargoJobPoolV1=Readonly<{environment:Readonly<Record<string,string|undefined>>;jobserver:JobserverV1;close:()=>Promise<readonly JobserverRetirementWarningV1[]>}>;

const sleepV1=(milliseconds:number,signal:AbortSignal):Promise<void>=>new Promise<void>((resolve,reject)=>{
 if(signal.aborted){reject(signal.reason);return;}
 const timer=setTimeout(()=>{signal.removeEventListener("abort",abort);resolve();},milliseconds),abort=()=>{clearTimeout(timer);reject(signal.reason);};
 signal.addEventListener("abort",abort,{once:true});
});

/** 🧾️ What the job pool needs from its caller. */
export type CargoJobPoolOptionsV1=Readonly<{environment:Readonly<Record<string,string|undefined>>;granted:number;directory?:string;style?:JobserverStyleV1;report?:(line:string)=>void;grow?:boolean;ports?:Partial<GrowthPortsV1>}>;

/** 🌱️ Opens the pool of one Cargo build with the jobs its grant carries and, when the build runs inside a capacity grant and the registered Repo executable is known, grows it with the host: the target is what the planner says the host carries with the memory of the running jobs counted as free again, never the enclosing grant's own size. */
export async function openCargoJobPoolV1(options:Readonly<CargoJobPoolOptionsV1>):Promise<CargoJobPoolV1>{
 const limited=localCargoJobserverTokensV1(1024,options.environment)<1024,granted=Math.max(1,localCargoJobserverTokensV1(Math.floor(options.granted),options.environment));
 const directory=mkdtempSync(join(options.directory??tmpdir(),"semio-jobs-")),style=options.style??defaultJobserverStyleV1(),jobserver=await createJobserverV1({version:1,tokens:granted,style},directory);
 const flags=jobserverMakeflagsV1(granted,jobserver.endpoint,style),environment:Record<string,string|undefined>={...options.environment,CARGO_MAKEFLAGS:flags,MAKEFLAGS:flags};
 delete environment.CARGO_BUILD_JOBS;
 const stop=new AbortController();let controller:Promise<void>|undefined;
 const grantId=options.environment.SEMIO_HOST_CAPACITY_GRANT;
 if(options.grow!==false&&!limited&&(options.ports!==undefined||grantId!==undefined&&options.environment.SEMIO_TOOL_REPO!==undefined)){
  let unitMegabytes=512;
  const ports:GrowthPortsV1={
   granted,unitMegabytes:()=>unitMegabytes,sleep:sleepV1,intervalMilliseconds:5000,waitMilliseconds:4000,refusedBackoffMilliseconds:15000,
   ...options.report?{report:options.report}:{},
   target:async running=>{const host=await readCompileUnitsHostV1({environment:{...options.environment,SEMIO_HOST_CAPACITY_PLAN:undefined},signal:stop.signal});unitMegabytes=host.unitMegabytes;return growthTargetV1(host,running);},
   hold:request=>holdPhysicalGrowthV1({environment:options.environment,directory:hostCapacityDirectoryV1(options.environment),id:request.id,megabytes:request.megabytes,floorMegabytes:request.floorMegabytes,signal:request.signal,waitMilliseconds:request.waitMilliseconds,write:line=>options.report?.(line)}),
   resize:tokens=>jobserver.resize(Math.min(1024,Math.max(1,tokens))),
   ...options.ports,
  };
  controller=runGrowthV1(ports,stop.signal).catch(()=>undefined);
 }
 return Object.freeze({environment,jobserver,close:async()=>{stop.abort();await controller;return retireJobserverV1(jobserver,directory);}});
}

/** 🎯️ The jobs the host carries, with the memory of the `running` jobs counted as free again, never limited by the enclosing grant. */
export function growthTargetV1(host:CompileUnitsHostV1,running:number):number{
 return planCompileUnitsV1({...host,grantedJobs:null,grantedMegabytes:null,reservedJobMegabytes:null,availableMegabytes:host.availableMegabytes===null?null:host.availableMegabytes+running*host.unitMegabytes},{needed:null}).preferred;
}

/** 🪪️ Whether the environment already hands the build a live jobserver (`--jobserver-auth`): a bare `-jN` in `MAKEFLAGS` names no pool, so Cargo ignores it and the build must get one. */
export function cargoJobserverInheritedV1(environment:Readonly<Record<string,string|undefined>>):boolean{
 return jobserverAuthFromEnvironmentV1(environment)!==null;
}

/** 🏗️ The one owner of `MAKEFLAGS`, `CARGO_MAKEFLAGS` and the pool endpoint of a gate-spawned Cargo: runs `run` with an environment that carries an inherited jobserver unchanged or else a pool of the grant's jobs that grows with the host, and retires the pool when `run` ends. */
export async function withCargoJobPoolV1<T>(options:Readonly<CargoJobPoolOptionsV1>,run:(environment:Readonly<Record<string,string|undefined>>)=>Promise<T>):Promise<T>{
 if(cargoJobserverInheritedV1(options.environment))return run(options.environment);
 const pool=await openCargoJobPoolV1(options);
 try{return await run(pool.environment);}finally{await pool.close();}
}
