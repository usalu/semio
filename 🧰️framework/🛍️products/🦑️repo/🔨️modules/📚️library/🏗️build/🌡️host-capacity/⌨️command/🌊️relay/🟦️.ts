import {spawn,type ChildProcess,type SpawnOptions} from "node:child_process";
import { sayBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🌊️ Spawns a command whose stdout and stderr are blocking: Bun marks its own stdio `O_NONBLOCK` once it wrote a line, and a child that inherits such a pipe shares the flag, so a burst of output meets a slow reader with `EAGAIN` (`Resource temporarily unavailable`) that Rust and C writers do not retry. A stream that is a terminal stays inherited (the child keeps `isatty`); any other stream becomes a fresh pipe whose child end is blocking and which the parent drains with backpressure into its own stream ([[ChildProcess]], https://man7.org/linux/man-pages/man2/open.2.html). */
export function spawnBlockingStdioV1(program:string,args:readonly string[],options:SpawnOptions,streams:Readonly<{stdout:NodeJS.WriteStream;stderr:NodeJS.WriteStream}>=process):ChildProcess{
 const child=spawn(program,[...args],{...options,stdio:["inherit",streams.stdout.isTTY?"inherit":"pipe",streams.stderr.isTTY?"inherit":"pipe"]});
 child.stdout?.pipe(streams.stdout,{end:false});
 child.stderr?.pipe(streams.stderr,{end:false});
 return child;
}

/** ⏱️ Milliseconds without progress (data read or consumer drained) the relay keeps draining the pipes after the direct child exited; a grandchild that still holds a pipe end (a leftover daemon, `cmd &`) must not keep the wrapper and its grant alive. */
export const RELAY_DRAIN_MILLISECONDS_V1=500;

/** 🧱️ Milliseconds after the direct child exited at which the relay stops draining whatever progress is made: a chatty orphan that keeps a pipe open and keeps writing would otherwise renew the progress drain for ever. */
export const RELAY_DRAIN_CEILING_MILLISECONDS_V1=5000;

/** 🏁 Resolves with the exit of the direct child as soon as it exited and the pipes are drained, no progress was made for the bounded drain or the ceiling after the exit passed; the pipes are then detached and destroyed, and a line names the orphan that still held them ([[ChildProcess]], https://nodejs.org/api/child_process.html#event-close). */
export function awaitBlockingStdioExitV1(child:ChildProcess,streams:Readonly<{stdout:NodeJS.WriteStream;stderr:NodeJS.WriteStream}>=process,drainMilliseconds:number=RELAY_DRAIN_MILLISECONDS_V1,ceilingMilliseconds:number=RELAY_DRAIN_CEILING_MILLISECONDS_V1):Promise<Readonly<{code:number|null;signal:NodeJS.Signals|null}>>{
 return new Promise((resolve,reject)=>{
  let finished=false,timer:ReturnType<typeof setTimeout>|undefined,ceiling:ReturnType<typeof setTimeout>|undefined,outcome:Readonly<{code:number|null;signal:NodeJS.Signals|null}>|undefined;
  const done=(orphaned:boolean):void=>{
   if(finished||outcome===undefined)return;
   finished=true;clearTimeout(timer);clearTimeout(ceiling);streams.stdout.off("drain",touch);streams.stderr.off("drain",touch);
   for(const pipe of [child.stdout,child.stderr])if(pipe){pipe.unpipe();pipe.destroy();}
   if(orphaned)sayBuildV1("host-capacity.capacity-a-background-process-still-holds-the");
   resolve(outcome);
  };
  child.once("error",error=>{if(!finished){finished=true;clearTimeout(timer);clearTimeout(ceiling);streams.stdout.off("drain",touch);streams.stderr.off("drain",touch);reject(error);}});
  const touch=():void=>{if(outcome!==undefined&&!finished){clearTimeout(timer);timer=setTimeout(()=>done(true),drainMilliseconds);}};
  child.stdout?.on("data",touch);child.stderr?.on("data",touch);streams.stdout.on("drain",touch);streams.stderr.on("drain",touch);
  child.once("exit",(code,signal)=>{outcome={code,signal};ceiling=setTimeout(()=>done(true),ceilingMilliseconds);touch();});
  child.once("close",()=>done(false));
 });
}
