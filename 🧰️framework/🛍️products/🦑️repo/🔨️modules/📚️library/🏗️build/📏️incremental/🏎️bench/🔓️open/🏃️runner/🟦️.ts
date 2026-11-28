import {spawn} from "node:child_process";
import {StringDecoder} from "node:string_decoder";
import {openEnvironmentV1,openLineFromOutputV1,openOutcomeV1,openPolicyV1,openScenariosV1,openValuesV1,type OpenOutcomeV1,type OpenScenarioSetV1} from "../🟦️.ts";
import {terminateOwnedChildTree} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";

const both=(english:string,german:string)=>`${english}\n${german}`;

/** 🚀️ What a probe command is: the arguments of `repo`, the environment to add and the sink for every output line as it arrives. */
export type OpenSpawnSpecV1=Readonly<{args:readonly string[];env:Readonly<Record<string,string>>;line(text:string):void}>;
/** 🏁️ How a probe command ended: its exit code. */
export type OpenSpawnedV1=Readonly<{exit:number|null}>;

/** 🧰️ The arguments of `repo` that run the Rust probe in the shared prototype store: the one `cargo test` of the policy, restricted to the probe by its name and run although it is ignored. */
export function openArgumentsV1():string[]{
 return ["cargo","--store=shared","--configuration=prototype","--",...openPolicyV1.cargo,openPolicyV1.filter,...openPolicyV1.harness];
}

/** 🏃️ Runs one first-open scenario through the given command runner and returns its closed outcome. The runner forwards the progress lines of the probe (`FIRST-OPEN-PROGRESS`) to `progress` while it runs, a cancellation rejects with the reason of the signal, and a failed command carries the tail of its output. */
export async function runFirstOpenScenarioV1(id:string,signal:AbortSignal,run:(spec:OpenSpawnSpecV1,signal:AbortSignal)=>Promise<OpenSpawnedV1>,progress:(stage:string)=>void=()=>{},set:OpenScenarioSetV1=openScenariosV1):Promise<OpenOutcomeV1>{
 const scenario=set.scenarios.find(row=>row.id===id);
 if(!scenario)throw Error(both(`Unknown first-open scenario: ${id}`,`Unbekanntes Szenario der ersten Öffnung: ${id}`));
 if(signal.aborted)throw signal.reason;
 const lines:string[]=[],progressMarker=openPolicyV1.progressMarker+" ";
 let bytes=0;
 const done=await run({args:openArgumentsV1(),env:openEnvironmentV1(scenario),line:text=>{
  bytes+=text.length+1;
  if(text.startsWith(progressMarker)){progress(`${id}:${text.slice(progressMarker.length)}`);return;}
  if(bytes<=openPolicyV1.maximumOutputBytes)lines.push(text);
 }},signal);
 if(signal.aborted)throw signal.reason;
 if(done.exit!==0)throw Error(both(`The first-open probe of ${id} failed (exit ${done.exit}): ${lines.slice(-12).join("\n")}`,`Die Sonde der ersten Öffnung von ${id} ist gescheitert (Exit ${done.exit}): ${lines.slice(-12).join("\n")}`));
 return openOutcomeV1(id,openValuesV1(scenario,openLineFromOutputV1(id,lines.join("\n"))),set);
}

/** 🔌️ Starts a command in its own process tree and hands every output line (both streams) to `line`; the tree is terminated when the signal aborts. */
export function openSpawnV1(command:string,args:readonly string[],cwd:string,env:Readonly<Record<string,string|undefined>>,line:(text:string)=>void,signal:AbortSignal):Promise<OpenSpawnedV1>{
 return new Promise((accept,reject)=>{
  if(signal.aborted){reject(signal.reason);return;}
  const child=spawn(command,[...args],{cwd,env:env as NodeJS.ProcessEnv,detached:process.platform!=="win32",stdio:["ignore","pipe","pipe"],windowsHide:true}),decoders=[new StringDecoder("utf8"),new StringDecoder("utf8")],pending=["",""],stop=()=>terminateOwnedChildTree(child);
  signal.addEventListener("abort",stop,{once:true});
  const scan=(at:0|1,chunk:Buffer)=>{
   pending[at]+=decoders[at]!.write(chunk);
   for(let cut=pending[at]!.indexOf("\n");cut>=0;cut=pending[at]!.indexOf("\n")){line(pending[at]!.slice(0,cut).replace(/\r$/u,""));pending[at]=pending[at]!.slice(cut+1);}
  };
  child.stdout!.on("data",(chunk:Buffer)=>scan(0,chunk));child.stderr!.on("data",(chunk:Buffer)=>scan(1,chunk));
  child.on("error",error=>{signal.removeEventListener("abort",stop);reject(error);});
  child.on("close",code=>{
   signal.removeEventListener("abort",stop);
   for(const rest of pending)if(rest)line(rest.replace(/\r$/u,""));
   if(signal.aborted){reject(signal.reason);return;}
   accept(Object.freeze({exit:code}));
  });
 });
}
