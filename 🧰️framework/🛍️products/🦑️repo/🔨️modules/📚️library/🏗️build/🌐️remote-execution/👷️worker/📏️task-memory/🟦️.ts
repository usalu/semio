import {decideRemoteExecutionOverGrantV1,type RemoteExecutionOverGrantSampleV1} from "../../🌡️load/🧮️need/🟦️.ts";
import needSchema from "../../🌡️load/🧮️need/🧬️schema/🔣️.json" with { type: "json" };
import {observeTreeMegabytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";

/** 👁️ How a worker reads the memory of the process tree of one task root: its footprint in megabytes now, or `null` when the host cannot say (the pid is gone, or no reader exists on this platform). */
export type RemoteExecutionTreeObserverV1=(pid:number)=>Promise<number|null>;

/** 📏️ The footprint of the process tree under a task root, by the very observer the host capacity gate and the warden use for every other grant (`observeTreeMegabytesV1`: `proc_pid_rusage` phys_footprint on macOS, `smaps_rollup` on Linux, private bytes on Windows; the tree is walked by parent links, so a child that left the process group is counted with the task that started it). The unit of the ledger: a resident-set sum would count shared and file-backed pages of every `bun` process again and read three to four times the footprint. A process whose parent died is not reachable by parent links and is not counted.
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts */
export const remoteExecutionTreeFootprintV1:RemoteExecutionTreeObserverV1=pid=>observeTreeMegabytesV1(pid);

/** 📋️ What a worker knows about the memory of its running tasks: the footprint of each task's process tree now, and, when the task ends, the largest sampled value. */
export type RemoteExecutionMeterV1=Readonly<{attach(task:string,pid:number):void;usage():readonly Readonly<{task:string;megabytes:number}>[];finish(task:string):number|undefined;close():void}>;

/** 🧮️ Samples the memory of the process trees of the attached tasks (one pass per `intervalMilliseconds` over all of them, only while one is attached), keeps the current and the peak value of each; a task that was never sampled, or that the observer cannot read, has no value (its worker reports none). Bounded by the number of running tasks.
 * @see ../../🧪️tests/📏️task-tree/🐍️.py */
export function createRemoteExecutionMeterV1(observe:RemoteExecutionTreeObserverV1,intervalMilliseconds:number):RemoteExecutionMeterV1{
 const tasks=new Map<string,{pid:number;current?:number;peak?:number}>();
 let timer:ReturnType<typeof setInterval>|undefined,reading=false;
 const sample=async():Promise<void>=>{
  if(reading||tasks.size===0)return;
  reading=true;
  try{
   await Promise.all([...tasks.values()].map(async row=>{
    const megabytes=await observe(row.pid).catch(()=>null);
    if(megabytes!==null&&tasks.has([...tasks].find(([,value])=>value===row)?.[0]??"")){row.current=megabytes;row.peak=Math.max(row.peak??0,megabytes);}
   }));
  }finally{reading=false;}
 };
 const stop=():void=>{if(timer!==undefined){clearInterval(timer);timer=undefined;}};
 return Object.freeze({
  attach(task,pid){tasks.set(task,{pid});if(timer===undefined){timer=setInterval(()=>{void sample();},intervalMilliseconds);timer.unref();}void sample();},
  usage(){return [...tasks].flatMap(([task,row])=>row.current===undefined?[]:[{task,megabytes:row.current}]);},
  finish(task){const peak=tasks.get(task)?.peak;tasks.delete(task);if(tasks.size===0)stop();return peak;},
  close(){tasks.clear();stop();},
 });
}

/** 🫀️ What the supervisor reads about the machine at one sample. */
export type RemoteExecutionSupervisedHostV1=Readonly<Pick<RemoteExecutionOverGrantSampleV1,"availableMegabytes"|"floorMegabytes"|"pressure">>;

/** 🚨️ Supervises one running task against its grant: samples it every `intervalMilliseconds` and calls `stop` once, with the sample that decided it, when {@link decideRemoteExecutionOverGrantV1} says so. A sample without a footprint or a host reading that fails counts for nothing. The returned function ends the supervision.
 * @see ../../🧪️tests/✋️over-grant/🟦️.ts */
export function superviseRemoteExecutionGrantV1(input:Readonly<{grantMegabytes:number;usedMegabytes:()=>number|undefined;host:()=>Promise<RemoteExecutionSupervisedHostV1>;stop:(sample:RemoteExecutionOverGrantSampleV1)=>void;intervalMilliseconds?:number}>):()=>void{
 let strikes=0,reading=false,ended=false;
 const timer=setInterval(()=>{
  const used=input.usedMegabytes();
  if(reading||used===undefined)return;
  reading=true;
  void input.host().then(host=>{
   if(ended)return;
   const sample={grantMegabytes:input.grantMegabytes,usedMegabytes:used,availableMegabytes:host.availableMegabytes,floorMegabytes:host.floorMegabytes,pressure:host.pressure,strikes},verdict=decideRemoteExecutionOverGrantV1(sample);
   strikes=verdict.strikes;
   if(verdict.stop){end();input.stop(sample);}
  }).catch(()=>{}).finally(()=>{reading=false;});
 },input.intervalMilliseconds??needSchema.definitions.OverGrant.const.sampleMilliseconds);
 const end=():void=>{ended=true;clearInterval(timer);};
 return end;
}
