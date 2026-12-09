import{spawn}from"node:child_process";
import{closeSync,createReadStream}from"node:fs";
import{constants as osConstants}from"node:os";
import{graphChildEnvironmentV1}from"../../../🧠️memory/🐏️child-environment/🟨️.mjs";
import{partitionDigestVariableV1,partitionRootVariableV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{SEALED_WORKSPACE_ROOT_VARIABLE_V1}from"../../🏠️workspace/🟦️.ts";

/** 🚀️ What a start of a sealed door needs: the launch arguments, where its snapshot is (an open descriptor the child inherits, else it is streamed from the path), the environment of the caller and what the sealed door adds to it. */
export type SealedDoorLaunchV1=Readonly<{
 launch:readonly string[];snapshotPath:string;snapshotDescriptor?:number;root:string;environment:NodeJS.ProcessEnv;readsGraph:boolean;
 pin?:string;pinned?:string;overrides?:Readonly<Record<string,string>>;startReportMilliseconds:number;timeoutMilliseconds?:number;
}>;

/** 🚀️ Starts the sealed front door of a snapshot and answers its exit status: the one place that spawns it, for the trampoline and for the candidate a verified promotion tests. The child gets the snapshot on its fourth descriptor and reports its start on the fifth; the status counts only when the door reported its start (or ended with 0, or was stopped by a signal), otherwise `undefined` (it never started, so a caller must not treat it as an answer). A caller's `timeoutMilliseconds` ends a door that does not end (`undefined`).
 * @see ./../🟦️.ts the trampoline, ../../✅️verification/🏃️promote/🟦️.ts the verified promotion */
export function runSealedDoorV1(input:SealedDoorLaunchV1):Promise<number|undefined>{
 return new Promise(accept=>{
  const child=spawn(process.execPath,[...input.launch],{windowsHide:true,stdio:["inherit","inherit","inherit",input.snapshotDescriptor??"pipe","pipe"],env:{...input.environment,...(input.readsGraph?graphChildEnvironmentV1():{}),...(input.pin&&input.pinned?{SEMIO_SEALED_PARTITION_PIN:input.pin,[partitionDigestVariableV1]:input.pinned,[partitionRootVariableV1]:input.root}:{}),[SEALED_WORKSPACE_ROOT_VARIABLE_V1]:input.root,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",...input.overrides}}),forwards=(["SIGINT","SIGTERM","SIGHUP"] as const).map(signal=>[signal,()=>{stopped=true;try{child.kill(signal);}catch{}}] as const);
  let ready=false,stopped=false,timer:ReturnType<typeof setTimeout>|undefined;
  for(const[signal,forward] of forwards)process.on(signal,forward);
  const finish=(value:number|undefined)=>{if(timer!==undefined)clearTimeout(timer);for(const[signal,forward] of forwards)process.off(signal,forward);accept(value);};
  if(input.timeoutMilliseconds!==undefined)timer=setTimeout(()=>{try{child.kill("SIGTERM");}catch{}finish(undefined);},input.timeoutMilliseconds);
  if(input.snapshotDescriptor!==undefined)try{closeSync(input.snapshotDescriptor);}catch{}
  const feed=child.stdio[3] as NodeJS.WritableStream|null;
  if(feed){feed.on("error",()=>{});createReadStream(input.snapshotPath).on("error",()=>{try{feed.end();}catch{}}).pipe(feed);}
  const report=child.stdio[4],reported=new Promise<void>(settle=>{if(!report){settle();return;}for(const event of["close","end","error"])report.once(event,()=>settle());});
  report?.on("data",()=>{ready=true;});
  child.once("error",()=>finish(undefined));
  child.once("close",(status,signal)=>{void new Promise<void>(accept=>{const wait=setTimeout(accept,input.startReportMilliseconds);void reported.then(()=>{clearTimeout(wait);accept();});}).then(()=>{const exit=status??(signal?128+(osConstants.signals[signal]??0):1);finish(ready||stopped||process.platform==="win32"||status===0?exit:undefined);});});
 });
}
