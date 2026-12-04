import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {incrementalChildEnvironmentV1} from "../../../🏃️runner/🟦️.ts";
import {PREVIEW_POLICY_V1,previewEditV1,previewObserveV1,previewParseProfileV1,previewSelectV1,previewSummaryV1,type PreviewReportV1,type PreviewResultV1,type PreviewSampleV1} from "../🟦️.ts";

/** 🚀️ One `repo` run: the program, its arguments, the place and the environment. */
export type PreviewCallV1=Readonly<{command:string;args:readonly string[];cwd:string;env:Record<string,string>}>;
/** 🏁️ What one run left: the exit code (null when it was stopped), the wall clock and the error output the profile is read from. */
export type PreviewRunV1=Readonly<{exit:number|null;wallMs:number;stderr:string}>;
/** 📮️ What the cycle needs from the host: starting a run, files in a private folder, the clock, progress, the cancellation check and the host numbers. */
export type PreviewPortsV1=Readonly<{
 spawn(call:PreviewCallV1,signal:AbortSignal):Promise<PreviewRunV1>;
 readText(path:string):Promise<string>;
 writeText(path:string,text:string):Promise<void>;
 workspace():Promise<string>;
 remove(path:string):Promise<void>;
 sha256(text:string):string;
 progress(stage:string):void|Promise<void>;
 check():void;
 clock():string;
 host():Readonly<{cpus:number;memoryMb:number;loadPerCore:number|null}>;
 signal:AbortSignal;
}>;
export type PreviewRequestV1=Readonly<{root:string;executable:string;project:string;files:Readonly<Record<string,string|undefined>>;scenarios:readonly string[]|"all";runs:number;environment:Readonly<Record<string,string|undefined>>}>;

/** 🧱️ Writes the stage of one scripted no-op edit (the landing tool's stage format: `stage.json` with the base hash, the base content by hash and the edited file under `tree`) into a private folder; the live file is only read. */
export async function previewStageV1(folder:string,file:string,live:string,edited:string,ports:Pick<PreviewPortsV1,"writeText"|"sha256">):Promise<string>{
 const hash=ports.sha256(live);
 await ports.writeText(join(folder,"base",hash),live);
 await ports.writeText(join(folder,"tree",file),edited);
 await ports.writeText(join(folder,"stage.json"),JSON.stringify({version:1,id:"preview-cycle",lane:"agent",title:"Scripted no-op edit",bases:{[file]:hash},deletes:[]},null,1)+"\n");
 return folder;
}

/** 🔌️ The command line of one cycle: the proof primitive of the landing tool builds a private overlay of the live tree plus the stage and runs the preview build inside it, with the phase profile switched on in JSON and every inherited build or invocation variable dropped except the few the build declares it needs. */
export function previewCallV1(request:Pick<PreviewRequestV1,"root"|"executable"|"project"|"environment">,stage:string):PreviewCallV1{
 const env=incrementalChildEnvironmentV1(request.environment,{[PREVIEW_POLICY_V1.profileVariable]:PREVIEW_POLICY_V1.profileValue}),declared=PREVIEW_POLICY_V1.environment,script=PREVIEW_POLICY_V1.script;
 for(const [key,value] of Object.entries(request.environment))if(value!==undefined&&(declared.keep.includes(key)||declared.prefixes.some(prefix=>key.startsWith(prefix))))env[key]=value;
 return Object.freeze({command:request.executable,args:[join(request.root,script),"repo",...PREVIEW_POLICY_V1.proofArguments,stage,"--",request.executable,script,"repo","run",request.project],cwd:request.root,env});
}

/** 🏃️ Runs the cycle `runs` times per selected scenario, every run on a new private stage (never the live tree), and attributes the wall time of each run to the declared phases from the profile it leaves; a failed or cancelled run is recorded, not hidden, and a cancellation stops after the run in flight. */
export async function runPreviewV1(request:PreviewRequestV1,ports:PreviewPortsV1):Promise<PreviewReportV1>{
 const started=ports.clock(),results:PreviewResultV1[]=[],runs=Math.min(request.runs,PREVIEW_POLICY_V1.maximumRuns);
 for(const {scenario,file} of previewSelectV1(request.files,request.scenarios)){
  const samples:PreviewSampleV1[]=[],live=await ports.readText(join(request.root,file));
  let reason:string|undefined;
  for(let run=1;run<=runs;run++){
   ports.check();await ports.progress(`${scenario.id}:${run}/${runs}`);
   const folder=await ports.workspace();let done:PreviewRunV1;
   try{
    const stage=await previewStageV1(folder,file,live,previewEditV1(live,run),ports);
    done=await ports.spawn(previewCallV1(request,stage),ports.signal);
   }catch(error){reason=(error as Error).message;break;}finally{await ports.remove(folder);}
   const seen=previewObserveV1(previewParseProfileV1(done.stderr),done.wallMs);
   samples.push(Object.freeze({run,exit:done.exit,wallMs:seen.wallMs,processes:seen.processes,phases:seen.phases}));
   if(done.exit!==0){const tail=done.stderr.split("\n").map(line=>line.trim()).filter(line=>line&&!line.startsWith("{")&&!line.startsWith("[script]")).slice(-2).join(" | ").slice(0,300);reason=`exit ${done.exit}`+(tail?`: ${tail}`:"");break;}
  }
  const summary=previewSummaryV1(samples);
  results.push(Object.freeze({scenario:scenario.id,status:summary.medianWallMs===null?"failed":"ran",...(reason===undefined?{}:{reason}),samples:Object.freeze(samples),summary}));
 }
 return Object.freeze({version:1,started,project:request.project,host:Object.freeze(ports.host()),results:Object.freeze(results)});
}

/** 🧵️ The real run of one call: the child is stopped with the signal and the declared timeout, its error output is kept up to the declared bound and its wall clock is measured around the run. */
export function previewSpawnV1(call:PreviewCallV1,signal:AbortSignal):Promise<PreviewRunV1>{
 return new Promise((resolve,reject)=>{
  const began=performance.now(),child=spawn(call.command,[...call.args],{cwd:call.cwd,env:call.env,stdio:["ignore","ignore","pipe"],windowsHide:true}),chunks:Buffer[]=[];let size=0,stopped=false;
  const stop=()=>{stopped=true;try{child.kill("SIGTERM");}catch{}},timer=setTimeout(stop,PREVIEW_POLICY_V1.timeoutMilliseconds);
  signal.addEventListener("abort",stop,{once:true});
  child.stderr.on("data",(chunk:Buffer)=>{if(size<PREVIEW_POLICY_V1.maximumOutputBytes){chunks.push(chunk);size+=chunk.length;}});
  child.on("error",error=>{clearTimeout(timer);reject(error);});
  child.on("close",code=>{clearTimeout(timer);signal.removeEventListener("abort",stop);resolve(Object.freeze({exit:stopped?null:code,wallMs:performance.now()-began,stderr:Buffer.concat(chunks).toString("utf8")}));});
 });
}

/** 🗃️ The real private files: a new folder under the system temporary folder per run, removed afterwards, and the SHA-256 of a text. */
export const previewFilesV1=Object.freeze({
 readText:(path:string)=>readFile(path,"utf8"),
 writeText:async(path:string,text:string)=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,text);},
 workspace:()=>mkdtemp(join(tmpdir(),"semio-preview-")),
 remove:(path:string)=>rm(path,{recursive:true,force:true}),
 sha256:(text:string)=>createHash("sha256").update(text).digest("hex")
});
