import{awaitBlockingStdioExitV1}from"../../../🏁️drained-exit/🟦️.ts";
import type{Readable,Writable}from"node:stream";
import{spawn}from"node:child_process";
import terminationSchema from "../../../../../../../../🔨️modules/🏃️process/🪓️termination/🧬️schema/🔣️.json" with {type:"json"};
import{closeSync,constants as fsConstants,createReadStream,openSync}from"node:fs";
import{constants as osConstants}from"node:os";
import{dirname}from"node:path";
import contentStoreSchemaV1 from"../../🌳️state/🧬️schema/🔣️.json"with{type:"json"};
import{graphChildEnvironmentV1}from"../../../🧠️memory/🐏️child-environment/🟨️.mjs";
import{partitionDigestVariableV1,partitionRootVariableV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{SEALED_WORKSPACE_ROOT_VARIABLE_V1}from"../../🏠️workspace/🟦️.ts";
import{pinScopePolicyV1,pinOwnerTokenV1}from"../../🪪️pin-scope/🟦️.ts";

/** 🚀️ What a start of a sealed door needs: the launch arguments, where its snapshot is (an open descriptor the child inherits, else it is streamed from the path), the environment of the caller and what the sealed door adds to it. */
export type SealedDoorLaunchV1=Readonly<{
 launch:readonly string[];snapshotPath:string;snapshotDescriptor?:number;root:string;environment:NodeJS.ProcessEnv;readsGraph:boolean;
 pin?:string;pinned?:string;pinRoot?:string;overrides?:Readonly<Record<string,string>>;startReportMilliseconds:number;timeoutMilliseconds?:number;reported?:boolean;
 readonly onNotStarted?:(detail:SealedDoorNotStartedV1)=>void;
}>;
/** 🧯️ Why a door gave no answer: it could not be spawned (`spawn`, with the error class and message), it did not end in time (`timeout`) or it ended without reporting its start (`exited-before-start`, with its exit status or signal and the first error line it wrote to its error stream). */
export type SealedDoorNotStartedV1=Readonly<{stage:"spawn"|"timeout"|"exited-before-start";exit:number|null;signal:string|null;error:string;line:string}>;

/** 🚀️ Starts the sealed front door of a snapshot and answers its exit status: the one place that spawns it, for the trampoline and for the candidate a verified promotion tests. The child gets the snapshot on its fourth descriptor and reports its start on the fifth (`reported:false`, a verb kernel the door enters under its role, has no fifth descriptor and answers with whatever status it ends with); the status counts only when the door reported its start (or ended with 0, or was stopped by a signal), otherwise `undefined` (it never started, so a caller must not treat it as an answer). A caller's `timeoutMilliseconds` ends a door that does not end (`undefined`).
 * @see ./../🟦️.ts the trampoline, ../../✅️verification/🏃️promote/🟦️.ts the verified promotion */
export function runSealedDoorV1(input:SealedDoorLaunchV1):Promise<number|undefined>{
 return new Promise(accept=>{
  let descriptor=input.snapshotDescriptor;
  let child:ReturnType<typeof spawn>;
  try{
   if(descriptor===undefined&&process.platform!=="win32")descriptor=openSync(input.snapshotPath,fsConstants.O_RDONLY|(fsConstants.O_NOFOLLOW??0));
   child=spawn(process.execPath,[...input.launch],{windowsHide:true,stdio:["inherit","inherit",input.onNotStarted?"pipe":"inherit",descriptor??"pipe",input.reported===false?"ignore":"pipe"],env:{...input.environment,...(input.readsGraph?graphChildEnvironmentV1():{}),...(input.pin&&input.pinned?{SEMIO_SEALED_PARTITION_PIN:input.pin,[partitionDigestVariableV1]:input.pinned,[partitionRootVariableV1]:input.pinRoot??input.root,[pinScopePolicyV1.owner]:pinOwnerTokenV1()}:{}),[SEALED_WORKSPACE_ROOT_VARIABLE_V1]:input.root,[contentStoreSchemaV1.definitions.Policy.const.contentsEnvironment]:dirname(dirname(input.snapshotPath)),BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",...input.overrides}});
  }catch(error){
   try{input.onNotStarted?.({stage:"spawn",exit:null,signal:null,error:String(error),line:""});}catch{}
   accept(undefined);return;
  }finally{if(descriptor!==undefined)try{closeSync(descriptor);}catch{}}
  const forwards=(["SIGINT","SIGTERM","SIGHUP"] as const).map(signal=>[signal,()=>{stopped=true;try{child.kill(signal);}catch{}}] as const);
  let ready=false,stopped=false,timedOut=false,timer:ReturnType<typeof setTimeout>|undefined,killTimer:ReturnType<typeof setTimeout>|undefined,firstLine="";
  const unanswered=(detail:Partial<SealedDoorNotStartedV1>&Pick<SealedDoorNotStartedV1,"stage">)=>{try{input.onNotStarted?.({exit:null,signal:null,error:"",line:firstLine,...detail});}catch{}};
  child.stderr?.on("data",(chunk:Buffer)=>{try{process.stderr.write(chunk);}catch{}if(firstLine===""){const lines=chunk.toString("utf8").split(/\r?\n/u).map(line=>line.trim()).filter(Boolean);firstLine=(lines.find(line=>/error|cannot|not found|unexpected/iu.test(line))??lines[0]??"").slice(0,300);}});
  for(const[signal,forward] of forwards)process.on(signal,forward);
  const finish=(value:number|undefined)=>{if(timer!==undefined)clearTimeout(timer);if(killTimer!==undefined)clearTimeout(killTimer);for(const[signal,forward] of forwards)process.off(signal,forward);accept(value);};
  if(input.timeoutMilliseconds!==undefined)timer=setTimeout(()=>{timedOut=true;try{child.kill("SIGTERM");}catch{}unanswered({stage:"timeout"});killTimer=setTimeout(()=>{try{child.kill("SIGKILL");}catch{}},terminationSchema.definitions.Policy.const.graceMilliseconds);},input.timeoutMilliseconds);
  const feed=child.stdio[3] as NodeJS.WritableStream|null;
  if(feed){feed.on("error",()=>{});createReadStream(input.snapshotPath).on("error",()=>{try{feed.end();}catch{}}).pipe(feed);}
  const report=child.stdio[4],reported=new Promise<void>(settle=>{if(!report){settle();return;}for(const event of["close","end","error"])report.once(event,()=>settle());});
  report?.on("data",()=>{ready=true;});
  child.once("error",error=>{unanswered({stage:"spawn",error:error.name+": "+error.message});if(!timedOut||!child.pid)finish(undefined);});
  void awaitBlockingStdioExitV1(child).then(({code:status,signal})=>{(report as Partial<Readable>|null|undefined)?.destroy?.();(feed as Partial<Writable>|null)?.destroy?.();if(timedOut){finish(undefined);return;}void new Promise<void>(accept=>{const wait=setTimeout(accept,input.startReportMilliseconds);void reported.then(()=>{clearTimeout(wait);accept();});}).then(()=>{const exit=status??(signal?128+(osConstants.signals[signal]??0):1);const answered=ready||stopped||process.platform==="win32"||status===0||input.reported===false;if(!answered)unanswered({stage:"exited-before-start",exit:status,signal});finish(answered?exit:undefined);});},()=>{if(timedOut)finish(undefined);});
 });
}
