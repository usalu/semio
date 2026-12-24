import {execFile,spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {join} from "node:path";

/** 🔌️ Runs one `repo` command in a working directory and answers its exit code and standard output; tests replace it. */
export type NativeCargoRunV1=(request:Readonly<{directory:string;args:readonly string[];signal?:AbortSignal;workspace?:string}>)=>Promise<Readonly<{code:number;stdout:string;stderr?:string}>>;

/** 🌐️ The environment of a nested `repo` command: the caller's, with a language when none is set (a worker service has no locale, and the command refuses without a language; its machine-read output is language-independent) and never in the promoting mode, in which `repo` answers no command natively and the store options of the native area are refused.
 * @see ../../../../../🏗️build/🏛️sealed/🔣️.json */
export const nativeChildEnvironmentV1=(environment:NodeJS.ProcessEnv=process.env,workspace?:string):NodeJS.ProcessEnv=>{
 const language=environment.SEMIO_LANGUAGE===undefined||environment.SEMIO_LANGUAGE==="",promoting=environment.SEMIO_REPO_SEAL?.toLowerCase()==="promote";
 return language||promoting||workspace!==undefined?{...environment,...language?{SEMIO_LANGUAGE:"en"}:{},...promoting?{SEMIO_REPO_SEAL:"sealed"}:{},...workspace===undefined?{}:{SEMIO_WORKSPACE_ROOT:workspace}}:environment;
};

const run:NativeCargoRunV1=request=>new Promise((resolve,reject)=>execFile(process.env.SEMIO_REPO_BINARY||"repo",[...request.args],{cwd:request.directory,windowsHide:true,maxBuffer:16*1048576,signal:request.signal,env:nativeChildEnvironmentV1(process.env,request.workspace)},(error,stdout,stderr)=>{
 if(error&&typeof (error as NodeJS.ErrnoException).code!=="number")reject(error);
 else resolve({code:error?(error as unknown as {code:number}).code:0,stdout,stderr});
}));

const PROGRESS=/^\s*at |^\[script\] (?:\{.*"stage":"(?!failed)|cache:[^:]+:\d+\/\d+$)|^\[[^\]]+\] still running after /u;

/** 🪤️ The reason of a failed collection from the lines a child said, oldest first: progress rows, heartbeats and stack frames are dropped and the END is kept, where a command names why it stopped. */
export const nativeFailureTailV1=(lines:readonly string[]):string=>lines.filter(line=>line.length>0&&!PROGRESS.test(line)).join(" | ").slice(-400);

/** 🕰️ The installed `repo` program is older than the store options of the native area `cargo-unit-hashes`: its TypeScript `cache` command refuses `--store`. */
export class NativeCargoUnsupportedV1 extends Error{}

const UNSUPPORTED=/(?:Unknown cache option|Unbekannte Option für cache): --store=/u;

/** 🦀️ Collects the compiler temporaries, the stale unit hashes, the idle incremental sessions and, for a needed volume, the least recently used units of the Cargo store through the native area `cargo-unit-hashes` (`repo cache gc --area=cargo-unit-hashes`): the one owner of these stages. Answers the bytes the native collection freed (in a dry run, would free); a failing collection throws. `store` is the cache store whose `u` root is collected; the command runs in the current repository.
 * @see ../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json */
export async function collectNativeCargoV1(store:string,options:Readonly<{dryRun:boolean;needBytes:number;signal?:AbortSignal;workspace?:string;write?:(line:string)=>void;run?:NativeCargoRunV1}>):Promise<number>{
 options.signal?.throwIfAborted();
 const args=["cache","gc","--area=cargo-unit-hashes","--store="+join(store,"u"),"--bytes",...options.dryRun?["--dry-run"]:[],...options.needBytes>0?[`--reclaim=${Math.floor(options.needBytes)}`]:[]],result=await(options.run??run)({directory:options.workspace??process.cwd(),args,signal:options.signal,...options.workspace===undefined?{}:{workspace:options.workspace}});
 options.signal?.throwIfAborted();
 const lines=[...result.stdout.split("\n"),...(result.stderr??"").split("\n")].filter(line=>line.length>0&&!/^\s*at /u.test(line)),reason=nativeFailureTailV1(lines.filter(line=>!/^bytes=\d+$/u.test(line))),bytes=lines.find(line=>/^bytes=\d+$/u.test(line));
 for(const line of lines)if(line!==bytes)options.write?.(line);
 if(result.code!==0&&lines.some(line=>UNSUPPORTED.test(line)))throw new NativeCargoUnsupportedV1("Native Cargo collection is not supported by the installed repo program: "+reason);
 if(result.code!==0||bytes===undefined)throw Error("Native Cargo collection failed with exit code "+result.code+(reason?": "+reason:""));
 return Number(bytes.slice("bytes=".length));
}

/** 🛟️ [`collectNativeCargoV1`] that never stops the collection behind it: a native stage that fails (a `repo` that does not answer the area, a refused claim) frees `0` bytes and is named by one line, so the lane stages that hold most of the image still run; only a cancellation is rethrown.
 * @see ./🟦️.ts */
export async function collectNativeCargoOrZeroV1(store:string,options:Parameters<typeof collectNativeCargoV1>[1]):Promise<number>{
 try{return await collectNativeCargoV1(store,options);}
 catch(error){options.signal?.throwIfAborted();options.write?.("[repo cache] cargo-unit-hashes: "+String((error as Error).message)+"; the idle lanes are collected without it");return 0;}
}

/** 🔌️ Runs one `repo` reclaim request that talks over its pipes: every standard output line goes to `onOutput` (which may answer the child on its standard input), every standard error line to `onReport`; tests replace it. */
export type NativeReclaimRunV1=(request:Readonly<{directory:string;args:readonly string[];signal?:AbortSignal;workspace?:string;onOutput:(line:string,reply:(text:string)=>void)=>void;onReport:(line:string)=>void}>)=>Promise<Readonly<{code:number}>>;

/** 🗣️ The real runner of a native reclaim request: spawns the `repo` binary, relays its lines and answers on its standard input; the default of every caller that has no scripted run. */
export const converse:NativeReclaimRunV1=request=>new Promise((resolve,reject)=>{
 const child=spawn(process.env.SEMIO_REPO_BINARY||"repo",[...request.args],{cwd:request.directory,windowsHide:true,env:nativeChildEnvironmentV1(process.env,request.workspace),signal:request.signal,stdio:["pipe","pipe","pipe"]});
 const reply=(text:string)=>{if(!child.stdin.destroyed)child.stdin.write(text+"\n");};
 createInterface({input:child.stdout}).on("line",line=>request.onOutput(line,reply));
 createInterface({input:child.stderr}).on("line",request.onReport);
 child.stdin.on("error",()=>{});
 child.on("error",reject);
 child.on("close",code=>resolve({code:code??1}));
});

/** 🏁️ How a native reclaim request ended (see the outcomes of the area `cargo-unit-hashes`). */
export type NativeReclaimResultV1=Readonly<{outcome:"not-due"|"reclaimed"|"nothing"|"joined"|"cooling"|"proceeded"|"unavailable";availableBytes:number;freedBytes:number}>;

/** ♻️ Reclaims the Rust image once through the native area `cargo-unit-hashes` (`repo cache gc --area=cargo-unit-hashes --request`): the one owner of the claim, the join and its bounds, the cooldown, the phase, the collection, the in-place kick and the fill report. This side only measures, because the honest available space of the image and the share rule of the ledger live here: the command asks (`?measure`) and gets the facts and the rule for the volume as one JSON line. Report lines are forwarded as they come; a cancelled request throws the reason of the signal.
 * @see ../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json */
export async function requestNativeReclaimV1(store:string,options:Readonly<{language:"en"|"de";measure:()=>Readonly<{volumeBytes:number;freeBytes:number;unmeasured?:true}>;rule:(volumeBytes:number)=>Readonly<{softAvailableBytes:number;targetAvailableBytes:number}>;report:(line:string)=>void;signal?:AbortSignal;run?:NativeReclaimRunV1}>):Promise<NativeReclaimResultV1>{
 options.signal?.throwIfAborted();
 const args=["cache","gc","--area=cargo-unit-hashes","--request","--store="+join(store,"u"),"--language="+options.language];
 let result:NativeReclaimResultV1|undefined;
 const finished=await(options.run??converse)({directory:process.cwd(),args,signal:options.signal,onReport:options.report,onOutput:(line,reply)=>{
  if(line==="?measure"){const facts=options.measure(),rule=facts.unmeasured?{softAvailableBytes:0,targetAvailableBytes:1}:options.rule(facts.volumeBytes);reply(JSON.stringify({volumeBytes:facts.volumeBytes,freeBytes:facts.freeBytes,...facts.unmeasured?{unmeasured:true}:{},...rule}));}
  else if(line.startsWith("result="))result=JSON.parse(line.slice("result=".length)) as NativeReclaimResultV1;
 }});
 options.signal?.throwIfAborted();
 if(finished.code===130)throw new DOMException("reclaim cancelled","AbortError");
 if(finished.code!==0||result===undefined)throw Error("Native reclaim of the Rust image failed with exit code "+finished.code);
 return result;
}

/** 🌱️ What one native single-flight collection removed: the lanes and lane incremental sets, the incremental sessions, the bytes the whole collection freed, the stale units it retired. */
export type NativeCollectedV1=Readonly<{lanes:number;incremental:number;sessions:number;nativeBytes:number;retired:number}>;

/** 🚰️ Collects the Rust cache root once through the native single flight (`repo cache gc --area=cargo-unit-hashes --store=<root> --bytes`): the native claim lets one collector at a time work, every other caller is told `running`; this is the one spawn bridge the launch retry, the lane growth, the recovery, the sidecar and the operator command share. Progress lines of the child reach `progress`, its other report lines `write`, an aborted `signal` stops the child (its exit status 130 rethrows as an abort), and a child that fails throws.
 * @see ../../../../../🏃️process/🦀️cargo/🛤️native/🚰️gc-once/🦀️.rs */
export async function collectNativeOnceV1(root:string,capacityBytes:number,options:Readonly<{demandBytes?:number;workspace?:string;signal?:AbortSignal;progress?:(done:number,total:number)=>void;write?:(line:string)=>void;run?:NativeReclaimRunV1}>={}):Promise<Readonly<{running:true}|{running:false;applied:NativeCollectedV1}>>{
 options.signal?.throwIfAborted();
 const demand=Math.max(0,Math.floor(options.demandBytes??0)),args=["cache","gc","--area=cargo-unit-hashes","--store="+root,"--capacity="+Math.max(0,Math.floor(capacityBytes)),"--bytes",...demand>0?["--reclaim="+demand]:[]];
 let running=false,unsupported=false,bytes:number|undefined,applied:Partial<Record<"lanes"|"incremental"|"retired",number>>={};
 const lastLines:string[]=[],remember=(line:string)=>{unsupported||=UNSUPPORTED.test(line);if(PROGRESS.test(line))return;lastLines.push(line);if(lastLines.length>6)lastLines.shift();};
 const finished=await(options.run??converse)({directory:options.workspace??process.cwd(),args,signal:options.signal,...options.workspace===undefined?{}:{workspace:options.workspace},onOutput:line=>{
  if(line==="running=1")running=true;
  else if(/^bytes=\d+$/u.test(line))bytes=Number(line.slice("bytes=".length));
  else if(line.startsWith("applied="))try{applied=JSON.parse(line.slice("applied=".length));}catch{}
  else{options.write?.(line);remember(line);}
 },onReport:line=>{const step=/^\[script\] cache:[^:]+:(\d+)\/(\d+)$/u.exec(line);if(step)options.progress?.(Number(step[1]),Number(step[2]));else{options.write?.(line);remember(line);}}});
 options.signal?.throwIfAborted();
 if(finished.code===130)throw new DOMException("collection cancelled","AbortError");
 if(finished.code!==0&&unsupported)throw new NativeCargoUnsupportedV1("Native Cargo collection is not supported by the installed repo program");
 if(finished.code!==0)throw Error("Native Cargo collection failed with exit code "+finished.code+(lastLines.length>0?": "+nativeFailureTailV1(lastLines):""));
 if(running)return{running:true};
 if(bytes===undefined)throw Error("Native Cargo collection answered no bytes");
 return{running:false,applied:{lanes:applied.lanes??0,incremental:applied.incremental??0,sessions:0,nativeBytes:bytes,retired:applied.retired??0}};
}
