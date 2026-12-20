import{spawn,spawnSync}from"node:child_process";
import{closeSync,existsSync,mkdirSync,openSync,readFileSync,renameSync,writeFileSync,writeSync}from"node:fs";
import{join}from"node:path";
import{connect}from"node:net";
import{SERVE_POLICY_V1,appendServeEventV1,serveClassifyLineV1,type ServeEventV1}from"../🧮️core/🟦️.ts";

/** 📜️ What the supervisor needs to own one launch; `launch.json` of the serve folder holds it for the detached process. */
export type ServeLaunchV1=Readonly<{name:string;argv:readonly string[];cwd:string;firstLogMs:number;readyMs:number;readyPattern?:string}>;

/** 🔌️ What the supervisor touches besides its folder: the clock, the environment of the child and the process start; tests replace them. */
export type ServeSupervisorPortsV1=Readonly<{now?:()=>number;environment?:NodeJS.ProcessEnv;spawnChild?:typeof spawn;terminate?:(pid:number)=>void;heartbeatMs?:number;probe?:(url:string)=>Promise<boolean>;probeMs?:number}>;

/** 🔌️ Whether something accepts a TCP connection at the host and port of the printed address (a printed address is a claim, the accepted connection is the proof). `0.0.0.0` is probed as `127.0.0.1`.
 * @see https://nodejs.org/api/net.html#netconnectoptions-connectlistener */
export function probeServeAddressV1(url:string,timeoutMs:number=1000):Promise<boolean>{
 return new Promise(resolve=>{
  let target:URL;
  try{target=new URL(url);}catch{resolve(false);return;}
  const host=target.hostname==="0.0.0.0"?"127.0.0.1":target.hostname.replace(/^\[|\]$/gu,""),port=Number(target.port||(target.protocol==="https:"?443:80));
  const socket=connect({host,port,timeout:timeoutMs});
  const done=(ok:boolean)=>{socket.destroy();resolve(ok);};
  socket.once("connect",()=>done(true));socket.once("timeout",()=>done(false));socket.once("error",()=>done(false));
 });
}

/** 🪓️ Ends a process tree without any repo module (the child is a process group leader on POSIX; `taskkill /T /F` on Windows); the stronger owned-tree termination of repo is preferred when it loads. */
export function terminateServeTreeV1(pid:number):void{
 if(!Number.isSafeInteger(pid)||pid<=0)return;
 if(process.platform==="win32"){try{spawnSync("taskkill",["/pid",String(pid),"/T","/F"],{stdio:"ignore",windowsHide:true});}catch{}return;}
 try{process.kill(-pid,"SIGKILL");}catch{try{process.kill(pid,"SIGKILL");}catch{}}
}

async function ownedTerminate():Promise<(pid:number)=>void>{
 try{return(await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts")).terminateOwnedProcessTree;}catch{return terminateServeTreeV1;}
}

/** 🥾️ Owns one launch until its process ends: creates the log first (an unwritable log fails at once), tees every output byte into it, beats a heartbeat, journals output, ready address, first failure and exit as events, fails a launch that writes nothing within the first-log deadline or is not ready within the ready deadline, and ends the child tree when the stop file appears or the supervisor is terminated. Resolves with the exit code of the supervisor (0 when the child ended after a requested stop, else 1 for a failed launch).
 * @see ../🧪️tests/🟦️.ts */
export async function superviseServeV1(directory:string,launch:ServeLaunchV1,ports:ServeSupervisorPortsV1={}):Promise<number>{
 const now=ports.now??Date.now,policy=SERVE_POLICY_V1,emit=(event:Omit<ServeEventV1,"atMs">)=>appendServeEventV1(directory,{...event,atMs:now()} as ServeEventV1);
 const logFile=join(directory,policy.logFile),heartbeat=join(directory,policy.heartbeatFile),stopFile=join(directory,policy.stopFile);
 const beat=()=>{try{const next=heartbeat+".tmp";writeFileSync(next,String(now()));renameSync(next,heartbeat);}catch{}};
 let fd:number;
 try{mkdirSync(directory,{recursive:true});fd=openSync(logFile,"w");writeSync(fd,"");}catch(error){
  try{emit({kind:"started",name:launch.name,argv:launch.argv,supervisorPid:process.pid,logFile});emit({kind:"failed",reason:"log-unwritable",line:(error as Error).message});}catch{}
  return 1;
 }
 emit({kind:"started",name:launch.name,argv:launch.argv,supervisorPid:process.pid,logFile});
 beat();
 const[command,...rest]=launch.argv,pattern=launch.readyPattern===undefined?undefined:new RegExp(launch.readyPattern,"u"),terminate=ports.terminate??await ownedTerminate();
 let child:ReturnType<typeof spawn>;
 try{
  child=(ports.spawnChild??spawn)(command!,[...rest],{cwd:launch.cwd,env:{...(ports.environment??process.env),[policy.supervisorEnvironment]:"1"},stdio:["ignore","pipe","pipe"],windowsHide:true,detached:process.platform!=="win32"});
 }catch(error){emit({kind:"failed",reason:"spawn-error",line:(error as Error).message});closeSync(fd);return 1;}
 let written=0,seen=false,ready=false,confirmed=false,failure=false,stopping=false,last="",failed=false,pending="";
 const finish=new Promise<{code:number|null;signal:string|null}>(resolve=>{
  child.once("error",error=>{if(!failed){failed=true;emit({kind:"failed",reason:"spawn-error",line:error.message});}resolve({code:null,signal:null});});
  child.once("close",(code,signal)=>resolve({code,signal}));
 });
 if(child.pid!==undefined)emit({kind:"spawned",childPid:child.pid});
 const kill=()=>{if(child.pid!==undefined)terminate(child.pid);};
 const fail=(reason:"no-log"|"ready-timeout",line:string)=>{if(failed||stopping)return;failed=true;emit({kind:"failed",reason,line});kill();};
 let probing=true;
 const awaitAddress=async(url:string)=>{
  const probe=ports.probe??probeServeAddressV1;
  while(probing&&!stopping&&!failed){
   if(await probe(url)){if(probing&&!stopping&&!failed){confirmed=true;emit({kind:"ready",url});}return;}
   await new Promise(resolve=>setTimeout(resolve,ports.probeMs??250));
  }
 };
 const handleLine=(raw:string)=>{
  const result=serveClassifyLineV1(raw,pattern);
  if(result.line==="")return;
  last=result.line;
  if(result.failure&&!failure){failure=true;emit({kind:"failure-line",line:result.line});}
  if(result.ready&&!ready){
   ready=true;
   if(result.url===null){confirmed=true;emit({kind:"ready",url:null});}
   else void awaitAddress(result.url);
  }
 };
 const take=(chunk:Buffer)=>{
  if(written<policy.maximumLogBytes){const slice=chunk.subarray(0,policy.maximumLogBytes-written);try{writeSync(fd,slice);}catch{}written+=slice.length;}
  if(!seen&&chunk.length>0){seen=true;emit({kind:"output"});}
  pending+=chunk.toString("utf8");
  const parts=pending.split(/\n|\r(?!\n)/u);pending=parts.pop()??"";
  if(pending.length>8192)pending=pending.slice(-4096);
  for(const part of parts)handleLine(part);
 };
 child.stdout?.on("data",take);child.stderr?.on("data",take);
 const stop=()=>{if(stopping)return;stopping=true;emit({kind:"stop-requested"});kill();};
 const timers:ReturnType<typeof setTimeout>[]=[];
 timers.push(setTimeout(()=>{if(!seen)fail("no-log","");},launch.firstLogMs),setTimeout(()=>{if(!confirmed)fail("ready-timeout",last);},launch.readyMs));
 const ticker=setInterval(()=>{beat();if(!stopping&&existsSync(stopFile))stop();},ports.heartbeatMs??policy.heartbeatMilliseconds);
 const onSignal=()=>stop();
 process.on("SIGTERM",onSignal);process.on("SIGINT",onSignal);
 const ended=await finish;
 probing=false;clearInterval(ticker);for(const timer of timers)clearTimeout(timer);
 process.off("SIGTERM",onSignal);process.off("SIGINT",onSignal);
 if(pending!=="")handleLine(pending);
 emit({kind:"exited",code:ended.code,signal:ended.signal,line:last});
 beat();
 try{closeSync(fd);}catch{}
 return stopping||(!failed&&ended.code===0)?0:1;
}

/** 🚪️ The entry of the detached supervisor process: `bun 🟦️.ts <serve folder>` reads `launch.json` of the folder. */
if(import.meta.main){
 const directory=process.argv[2];
 if(directory===undefined)process.exit(2);
 const launch=JSON.parse(readFileSync(join(directory,SERVE_POLICY_V1.launchFile),"utf8")) as ServeLaunchV1;
 process.exitCode=await superviseServeV1(directory,launch);
}
