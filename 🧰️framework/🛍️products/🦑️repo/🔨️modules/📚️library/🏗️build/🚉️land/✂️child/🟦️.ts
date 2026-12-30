import type {ChildProcess} from "node:child_process";
import policy from "./🔣️.json" with {type:"json"};
import {landTextV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";

const live=new Set<ChildProcess>();
const signalGroup=(child:ChildProcess,signal:"SIGTERM"|"SIGKILL"):void=>{try{if(process.platform==="win32"||child.pid===undefined)child.kill(signal);else process.kill(-child.pid,signal);}catch{try{child.kill(signal);}catch{}}};
let guarding=false;

/** ✂️ Ties a child that was spawned in its own process group to a cancellation: the group is asked to end and killed after the declared grace, and it is killed when this process ends first. `ended` takes the ties away once the child has closed.
 * @see ./🧬️schema/🔣️.json */
export function landTiedChildV1(child:ChildProcess,signal?:AbortSignal,graceMilliseconds:number=policy.stopGraceMilliseconds):Readonly<{stop:()=>void;ended:()=>void}>{
 if(!guarding){guarding=true;process.on("exit",()=>{for(const held of live)signalGroup(held,"SIGKILL");});}
 let hard:ReturnType<typeof setTimeout>|undefined;
 const stop=():void=>{signalGroup(child,"SIGTERM");hard??=setTimeout(()=>signalGroup(child,"SIGKILL"),graceMilliseconds);};
 live.add(child);
 signal?.addEventListener("abort",stop,{once:true});
 if(signal?.aborted)stop();
 return Object.freeze({stop,ended:()=>{clearTimeout(hard);signal?.removeEventListener("abort",stop);live.delete(child);}});
}

/** 🛑️ The cancellation of a command: the first SIGINT or SIGTERM says at once that it ends and aborts; a second one, or `graceMilliseconds` without an end, ends the process. `close` takes the handlers away. */
export function landCancelV1(say:(key:LandTextKeyV1,values?:Record<string,string|number>)=>void,ports:Readonly<{exit?:(code:number)=>void;graceMilliseconds?:number;on?:(signal:NodeJS.Signals,listener:()=>void)=>void;off?:(signal:NodeJS.Signals,listener:()=>void)=>void}>={}):Readonly<{signal:AbortSignal;close:()=>void}>{
 const controller=new AbortController(),grace=ports.graceMilliseconds??policy.cancelGraceMilliseconds,exit=ports.exit??((code:number)=>process.exit(code)),on=ports.on??((signal,listener)=>{process.on(signal,listener);}),off=ports.off??((signal,listener)=>{process.off(signal,listener);});
 let timer:ReturnType<typeof setTimeout>|undefined;
 const hard=(key:LandTextKeyV1):void=>{say(key);exit(130);};
 const listener=():void=>{
  if(controller.signal.aborted)return hard("cancel.hard");
  say("cancel.first",{seconds:grace/1000});
  timer=setTimeout(()=>hard("cancel.late"),grace);timer.unref?.();
  controller.abort();
 };
 on("SIGINT",listener);on("SIGTERM",listener);
 return {signal:controller.signal,close:()=>{clearTimeout(timer);off("SIGINT",listener);off("SIGTERM",listener);}};
}
