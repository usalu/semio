import {spawn} from "node:child_process";
import {MessageChannel,receiveMessageOnPort,Worker} from "node:worker_threads";

/** ⏱️ How much longer than the deadline of its parent a probe lives by its own clock, and the deadline of a probe whose parent sets none. */
export const guardedProbePolicyV1=Object.freeze({graceMilliseconds:2_000,deadlineMilliseconds:120_000,maximumBytes:1_048_576});

/** 🪢️ The guard of a probe process, run on a thread of its own so that code which never yields cannot hold it: the process kills itself when the pipe on its standard input closes (the parent is gone, however it ended) or when its own deadline passes. */
export const probeGuardV1=`const {parentPort,workerData}=require("node:worker_threads");const end=()=>process.kill(process.pid,"SIGKILL");setTimeout(end,workerData);require("node:fs").createReadStream(null,{fd:0}).on("end",end).on("error",end).resume();parentPort.postMessage(0);`;

/** 🛡️ The program of a guarded probe: `body` runs once the guard runs, and the guard holds no probe alive that has finished its work. Its standard input must be a pipe its parent keeps open. */
export const guardedProgramV1=(body,deadlineMs=guardedProbePolicyV1.deadlineMilliseconds)=>`const {Worker}=require("node:worker_threads");const guard=new Worker(${JSON.stringify(probeGuardV1)},{eval:true,workerData:${Math.ceil(deadlineMs)}});guard.once("message",async()=>{guard.unref();${body}});`;

/** 🧰️ The program that runs an external tool, which cannot carry a guard itself: it kills the tool when its own standard input closes or its deadline passes, and ends with the tool's status. It runs no code of others, so it needs no thread. */
export const guardedToolProgramV1=(command,args,deadlineMs=guardedProbePolicyV1.deadlineMilliseconds)=>`const child=require("node:child_process").spawn(${JSON.stringify(command)},${JSON.stringify(args)},{stdio:["ignore","ignore","inherit"],windowsHide:true});const stop=()=>{child.kill("SIGKILL");process.exit(1);};require("node:fs").createReadStream(null,{fd:0}).on("end",stop).on("error",stop).resume();setTimeout(stop,${Math.ceil(deadlineMs)});child.on("error",error=>process.stderr.write("error: "+error.message,()=>process.exit(1)));child.on("exit",code=>process.exit(code??1));`;

const SUPERVISOR=`const {workerData:{port,flag,command,args,options}}=require("node:worker_threads");const {spawn}=require("node:child_process");const out=[],err=[];let size=0,failure,timer;const done=row=>{clearTimeout(timer);port.postMessage({...row,stdout:Buffer.concat(out).toString("utf8"),stderr:Buffer.concat(err).toString("utf8")});Atomics.store(flag,0,1);Atomics.notify(flag,0);};try{const child=spawn(command,args,{stdio:["pipe","pipe","pipe"],env:options.env,cwd:options.cwd,windowsHide:true});const stop=code=>{failure??=Object.assign(Error(code),{code});child.kill("SIGKILL");};const keep=into=>chunk=>{size+=chunk.length;if(size>options.maxBuffer)stop("ENOBUFS");else into.push(chunk);};child.stdout.on("data",keep(out));child.stderr.on("data",keep(err));child.stdin.on("error",()=>{});if(options.timeout>0)timer=setTimeout(()=>stop("ETIMEDOUT"),options.timeout);child.on("error",error=>done({status:null,signal:null,failure:{message:error.message,code:error.code}}));child.on("close",(status,signal)=>done({status,signal,failure:failure&&{message:failure.message,code:failure.code}}));}catch(error){done({status:null,signal:null,failure:{message:error.message,code:error.code}});}`;

/** 🚪️ Runs a guarded program and waits for it in this thread, answering like `spawnSync` with `utf8` text. `spawnSync` itself closes the standard input of its child at once; here a thread of this process holds the pipe, so it closes exactly when this process ends. */
export function guardedSpawnSyncV1(command,args,{timeout=guardedProbePolicyV1.deadlineMilliseconds,maxBuffer=guardedProbePolicyV1.maximumBytes,env=process.env,cwd}={}){
 const {port1,port2}=new MessageChannel(),flag=new Int32Array(new SharedArrayBuffer(4));
 const worker=new Worker(SUPERVISOR,{eval:true,workerData:{port:port2,flag,command,args,options:{timeout,maxBuffer,env:{...env},cwd}},transferList:[port2]});
 Atomics.wait(flag,0,0,timeout+2*guardedProbePolicyV1.graceMilliseconds);
 const row=receiveMessageOnPort(port1)?.message??{status:null,signal:null,stdout:"",stderr:"",failure:{message:"ETIMEDOUT",code:"ETIMEDOUT"}};
 worker.terminate();
 port1.close();
 return {status:row.status,signal:row.signal,stdout:row.stdout,stderr:row.stderr,error:row.failure&&Object.assign(Error(row.failure.message),{code:row.failure.code})};
}
