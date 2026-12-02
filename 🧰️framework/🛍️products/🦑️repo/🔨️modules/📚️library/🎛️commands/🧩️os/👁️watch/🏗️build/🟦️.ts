import {isAbsolute} from "node:path";
import {createInterface} from "node:readline";
import {startToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {terminateOwnedChildTree} from "../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {CARGO_RELAY_SCRIPT,CARGO_RELAY_BUDGET_ENV} from "../../../../🏃️process/🟦️.ts";

/** 🧾️ Reads the exact runner executable from Cargo compiler-artifact output. */
export function osRunnerArtifactV1(message:unknown):string|undefined{
 if(!message||typeof message!=="object")return;
 const row=message as {reason?:unknown;target?:{name?:unknown;kind?:unknown};executable?:unknown};
 return row.reason==="compiler-artifact"&&row.target?.name==="semio-os-run"&&Array.isArray(row.target.kind)&&row.target.kind.includes("bin")&&typeof row.executable==="string"&&isAbsolute(row.executable)?row.executable:undefined;
}

/** 🏗️ Builds under the ordinary Cargo relay and returns only after its compiler lease ends. */
export async function buildOsRunnerV1(root:string,env:NodeJS.ProcessEnv,signal:AbortSignal,budgetMs:number):Promise<string>{
 signal.throwIfAborted();
 const child=startToolV1("repo",[CARGO_RELAY_SCRIPT,"relay","build","-p","semio-os-run","--bin","semio-os-run","--message-format=json"],{cwd:root,env:{...env,[CARGO_RELAY_BUDGET_ENV]:String(budgetMs)},stdio:["ignore","pipe","inherit"],caller:import.meta.url});
 const abort=()=>terminateOwnedChildTree(child);signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();
 const ended=new Promise<number>((resolve,reject)=>{child.once("error",reject);child.once("close",(code,signal)=>signal?reject(Error("OS runner build stopped: "+signal)):resolve(code??1));});
 try{
  const selected=new Set<string>();
  for await(const line of createInterface({input:child.stdout!,crlfDelay:Infinity})){
   if(Buffer.byteLength(line)>(8<<20))throw Error("Cargo compiler message exceeds its bound");
   let message:any;try{message=JSON.parse(line);}catch{if(line)console.error(line);continue;}
   const executable=osRunnerArtifactV1(message);if(executable)selected.add(executable);
   if(message?.reason==="compiler-message"&&typeof message.message?.rendered==="string")process.stderr.write(message.message.rendered);
  }
  if(await ended!==0)throw Error("OS runner build failed");signal.throwIfAborted();
  if(selected.size!==1)throw Error("Expected exactly one OS runner executable");
  return [...selected][0]!;
 }catch(error){terminateOwnedChildTree(child);await ended.catch(()=>undefined);throw error;}finally{signal.removeEventListener("abort",abort);}
}
