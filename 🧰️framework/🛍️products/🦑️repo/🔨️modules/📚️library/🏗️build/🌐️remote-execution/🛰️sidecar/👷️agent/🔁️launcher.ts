import {spawn,type ChildProcess} from "node:child_process";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import policy from "./🔁️readiness.json";

/** 🧭️ Launches only the closed readiness command and retains its exact child until exit. */
export function runOwnedProcessReadinessV1(input:Readonly<{repo:string;root:string;environment:NodeJS.ProcessEnv;signal:AbortSignal}>,ports:Readonly<{spawn:typeof spawn;terminate:(child:ChildProcess)=>Promise<void>}>={spawn,terminate:child=>terminateOwnedChildTreeGracefullyV1(child,{graceMilliseconds:2000})}):Promise<boolean>{
 if(input.signal.aborted)return Promise.resolve(false);
 return new Promise(resolve=>{
  let child:ChildProcess;
  try{child=ports.spawn(input.repo,policy.arguments,{cwd:input.root,env:input.environment,stdio:"ignore",windowsHide:true,detached:process.platform!=="win32"});}catch{return resolve(false);}
  let ended=false;
  const abort=():void=>{void ports.terminate(child).catch(()=>undefined);};
  const finish=(success:boolean):void=>{if(ended)return;ended=true;input.signal.removeEventListener("abort",abort);resolve(success&&!input.signal.aborted);};
  child.once("error",()=>finish(false));child.once("close",code=>finish(code===0));
  input.signal.addEventListener("abort",abort,{once:true});if(input.signal.aborted)abort();
 });
}
