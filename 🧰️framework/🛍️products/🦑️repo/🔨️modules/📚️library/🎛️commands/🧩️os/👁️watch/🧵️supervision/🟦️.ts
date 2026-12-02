import {spawn,type ChildProcess,type SpawnOptions} from "node:child_process";
import {isAbsolute} from "node:path";
import type {Readable,Writable} from "node:stream";
import {studioWatchEventV1} from "../🟦️.ts";
import {terminateOwnedChildTree} from "../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";

const maximumNativeFrameBytes=64<<20;

/** 📨 Reads bounded newline-delimited UTF-8 frames without buffering the stream. */
async function* frames(source:Readable):AsyncGenerator<unknown>{
 let pending=Buffer.alloc(0);
 for await(const chunk of source){
  const bytes=Buffer.isBuffer(chunk)?chunk:Buffer.from(chunk);
  let start=0;
  for(let at=bytes.indexOf(10);at>=0;at=bytes.indexOf(10,start)){
   const tail=bytes.subarray(start,at);if(pending.length+tail.length>maximumNativeFrameBytes)throw Error("Native watch frame exceeds its bound");
   const line=pending.length?Buffer.concat([pending,tail]):tail;pending=Buffer.alloc(0);start=at+1;
   if(!line.length)throw Error("Empty native watch frame");
   yield JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(line));
  }
  const tail=bytes.subarray(start);if(pending.length+tail.length>maximumNativeFrameBytes)throw Error("Native watch frame exceeds its bound");
  if(tail.length)pending=Buffer.concat([pending,tail]);
 }
 if(pending.length)throw Error("Native watch stream ended inside a frame");
}

/** 📬️ Forwards the ready handshake and ordered neutral events with one backpressured writer. */
export async function forwardStudioFramesV1(source:Readable,start:()=>Writable):Promise<void>{
 let destination:Writable|undefined;
 for await(const frame of frames(source)){
  const event=studioWatchEventV1(frame);
  if(destination===undefined){if(event!==null)throw Error("Native watcher must be ready before changes");destination=start();await write(destination,{version:1,ready:true});continue;}
  if(event===null)throw Error("Duplicate native watcher ready frame");
  await write(destination,event);
 }
 if(destination===undefined)throw Error("Native watcher ended before ready");
}

function write(destination:Writable,value:unknown):Promise<void>{
 return new Promise((resolve,reject)=>destination.write(JSON.stringify(value)+"\n",error=>error?reject(error):resolve()));
}

/** 🏃️ Owns the native watcher and compiled runner until cancellation, runner exit or a broken watch stream. */
export async function superviseStudioWatchV1(options:{watcher:string;executable:string;bundle:string;cwd:string;args:readonly string[];env:NodeJS.ProcessEnv;signal:AbortSignal;spawnProcess?:(program:string,args:string[],options:SpawnOptions)=>ChildProcess}):Promise<void>{
 if(!isAbsolute(options.watcher)||!isAbsolute(options.executable)||!isAbsolute(options.bundle))throw Error("Absolute watcher, runner and bundle paths required");
 options.signal.throwIfAborted();
 const start=options.spawnProcess??spawn;
 const watcher=start(options.watcher,["watch","--root",options.bundle,"--latency-ms","5","--exclude","runs","--exclude","cache"],{cwd:options.cwd,env:options.env,stdio:["pipe","pipe","inherit"],windowsHide:true});
 watcher.stdin?.on("error",()=>undefined);
 let runner:ChildProcess|undefined,stopping=false,runnerDone:Promise<{code:number|null;signal:NodeJS.Signals|null}>|undefined;
 const result=(child:ChildProcess)=>new Promise<{code:number|null;signal:NodeJS.Signals|null}>((resolve,reject)=>{child.once("error",reject);child.once("close",(code,signal)=>resolve({code,signal}));});
 const watcherDone=result(watcher);watcherDone.catch(()=>undefined);
 const stop=()=>{if(stopping)return;stopping=true;runner?.stdin?.end();watcher.stdin?.end();};
 const onSignal=()=>stop();process.once("SIGINT",onSignal);process.once("SIGTERM",onSignal);options.signal.addEventListener("abort",stop,{once:true});
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  const readyTimeout=new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(Error("Native watcher ready timed out")),30000);});
  const forward=forwardStudioFramesV1(watcher.stdout!,()=>{
   if(stopping)throw Error("Watch cancelled before ready");
   if(timer)clearTimeout(timer);
   runner=start(options.executable,[...options.args],{cwd:options.cwd,env:options.env,stdio:["pipe","inherit","inherit"],windowsHide:true});
   runnerDone=result(runner);runnerDone.catch(()=>undefined);runner.stdin?.on("error",()=>undefined);
   return runner.stdin!;
  });
  const ended=forward.then(()=>{if(!stopping)throw Error("Native watcher stream ended");});
  const runEnded=new Promise<void>((resolve,reject)=>{const poll=()=>{if(runnerDone){runnerDone.then(({code,signal})=>{if(!stopping&&(code!==0||signal))reject(Error("OS runner exited: "+(signal??code)));else resolve();},reject);}else if(stopping)resolve();else setTimeout(poll,5);};poll();});
  const watchEnded=watcherDone.then(()=>{if(!stopping)throw Error("Native watcher exited");});
  await Promise.race([readyTimeout,ended,runEnded,watchEnded]);
 }finally{
  if(timer)clearTimeout(timer);stop();
  const killer=setTimeout(()=>{terminateOwnedChildTree(watcher);if(runner)terminateOwnedChildTree(runner);},5000);killer.unref?.();
  await Promise.allSettled([watcherDone,...runnerDone?[runnerDone]:[]]);clearTimeout(killer);
  process.removeListener("SIGINT",onSignal);process.removeListener("SIGTERM",onSignal);options.signal.removeEventListener("abort",stop);
 }
}
