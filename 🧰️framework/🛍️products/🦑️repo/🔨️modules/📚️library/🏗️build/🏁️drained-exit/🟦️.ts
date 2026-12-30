import type{ChildProcess}from"node:child_process";
import{sayBuildV1}from"../📖️texts/🟦️.ts";
import{processPidEndedV1}from"../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{createCliSinkV1,withProgressSinkV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import settlement from"../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🏁️settlement/🧬️schema/🔣️.json"with{type:"json"};
import policy from"./🔣️.json"with{type:"json"};

/** ⏱️ Milliseconds without progress (data read or consumer drained) the relay keeps draining the pipes after the direct child exited; a grandchild that still holds a pipe end (a leftover daemon, `cmd &`) must not keep the wrapper and its grant alive. */
export const RELAY_DRAIN_MILLISECONDS_V1=500;

/** 🧱️ Milliseconds after the direct child exited at which the relay stops draining whatever progress is made: a chatty orphan that keeps a pipe open and keeps writing would otherwise renew the progress drain for ever. */
export const RELAY_DRAIN_CEILING_MILLISECONDS_V1=5000;

/** 🕳️ Says in English and German that the end of a command was never reported, and with which status it counts. */
function sayUnreported(stream:NodeJS.WriteStream,pid:number|undefined,status:number|null):void{
 for(const language of["en","de"]as const)stream.write(policy.texts[status===null?"unknown":"known"][language].replace("{pid}",String(pid??"-")).replace("{status}",String(status))+"\n");
}

/** 🏁 Resolves with the exit of the direct child as soon as it exited and the pipes are drained, no progress was made for the bounded drain or the ceiling after the exit passed; the pipes are then detached and destroyed, and a line names the orphan that still held them ([[ChildProcess]], https://nodejs.org/api/child_process.html#event-close). */
export function awaitBlockingStdioExitV1(child:ChildProcess,streams:Readonly<{stdout:NodeJS.WriteStream;stderr:NodeJS.WriteStream}>=process,drainMilliseconds:number=RELAY_DRAIN_MILLISECONDS_V1,ceilingMilliseconds:number=RELAY_DRAIN_CEILING_MILLISECONDS_V1,lost:Readonly<{livenessMilliseconds:number;graceMilliseconds:number}>=settlement.definitions.Policy.const):Promise<Readonly<{code:number|null;signal:NodeJS.Signals|null}>>{
 return new Promise((resolve,reject)=>{
  let finished=false,endedAt:number|undefined,timer:ReturnType<typeof setTimeout>|undefined,ceiling:ReturnType<typeof setTimeout>|undefined,outcome:Readonly<{code:number|null;signal:NodeJS.Signals|null}>|undefined;
  const done=(orphaned:boolean):void=>{
   if(finished||outcome===undefined)return;
   finished=true;clearInterval(watch);clearTimeout(timer);clearTimeout(ceiling);streams.stdout.off("drain",touch);streams.stderr.off("drain",touch);
   for(const pipe of [child.stdout,child.stderr])if(pipe){pipe.unpipe();pipe.destroy();}
   if(orphaned){
    const say=():void=>sayBuildV1("host-capacity.capacity-a-background-process-still-holds-the");
    if(streams.stderr===process.stderr)say();else withProgressSinkV1(createCliSinkV1({write:line=>{streams.stderr.write(line+"\n");}}),say);
   }
   resolve(outcome);
  };
  child.once("error",error=>{if(!finished){finished=true;clearInterval(watch);clearTimeout(timer);clearTimeout(ceiling);streams.stdout.off("drain",touch);streams.stderr.off("drain",touch);reject(error);}});
  const touch=():void=>{if(outcome!==undefined&&!finished){clearTimeout(timer);timer=setTimeout(()=>done(true),drainMilliseconds);}};
  child.stdout?.on("data",touch);child.stderr?.on("data",touch);streams.stdout.on("drain",touch);streams.stderr.on("drain",touch);
  const settle=(code:number|null,signal:NodeJS.Signals|null):void=>{if(outcome!==undefined)return;clearInterval(watch);outcome={code,signal};ceiling=setTimeout(()=>done(true),ceilingMilliseconds);touch();};
  const watch=setInterval(()=>{
   const known=typeof child.exitCode==="number"||typeof child.signalCode==="string",ended=known||child.pid!==undefined&&processPidEndedV1(child.pid);
   endedAt=ended?endedAt??Date.now():undefined;
   if(endedAt===undefined||Date.now()-endedAt<lost.graceMilliseconds)return;
   sayUnreported(streams.stderr,child.pid,child.exitCode??null);
   settle(child.exitCode??null,child.signalCode??null);
  },lost.livenessMilliseconds);
  child.once("exit",settle);
  child.once("close",()=>done(false));
 });
}
