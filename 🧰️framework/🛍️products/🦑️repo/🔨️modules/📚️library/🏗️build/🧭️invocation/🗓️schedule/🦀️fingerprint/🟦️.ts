import {Worker} from "node:worker_threads";
import {join} from "node:path";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import type {RustGraphV1} from "../../../🦀️rust-change/🟦️.ts";
import type {planScheduledCargoV1} from "../🟦️.ts";

export type CargoFingerprintInputV1 = readonly [root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv];
export type CargoFingerprintRequestV1 = Readonly<{kind:"fingerprint"|"plan";input:CargoFingerprintInputV1;graph?:RustGraphV1|null}>;
/** 📐️ The fingerprint, class and reservation a `repo cargo` command is planned with. */
export type CargoPlanV1 = Awaited<ReturnType<typeof planScheduledCargoV1>>;

async function cargoSourceWorkerV1(workerData:CargoFingerprintRequestV1,signal?:AbortSignal):Promise<unknown>{
 signal?.throwIfAborted();
 const worker=new Worker(join(import.meta.dir,"👷️worker.ts"),{workerData});
 return new Promise((resolve,reject)=>{
  let value:unknown,received=false,failure:unknown;
  const abort=()=>{failure=signal?.reason;void worker.terminate().catch(()=>undefined);};
  worker.on("message",result=>{
   if(received){failure=refuseBuildV1("failed","invocation.cargo-source-worker-sent-several-fingerprints");void worker.terminate().catch(()=>undefined);return;}
   received=true;value=result;
  });
  worker.once("error",error=>{failure=error;});
  worker.once("exit",code=>{
   signal?.removeEventListener("abort",abort);
   if(signal?.aborted||failure!==undefined||code!==0){reject(signal?.reason??failure??refuseBuildV1("failed","invocation.cargo-source-worker-ended-with-exit",{code:String(code)}));return;}
   resolve(value);
  });
  signal?.addEventListener("abort",abort,{once:true});
  if(signal?.aborted)abort();
 });
}

const cargoDigest=(value:unknown):string|undefined=>typeof value==="string"&&/^(?:[a-f0-9]{64}|unresolved:[a-f0-9-]{36})$/u.test(value)?value:undefined;
const invalid=()=>refuseBuildV1("invalid","invocation.cargo-source-worker-returned-an-invalid-fingerprint");

/** 🧵️ Measures Cargo source without occupying the scheduler event loop and waits for worker exit on cancellation. */
export async function cargoFingerprintInWorkerV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<string>{
 const digest=cargoDigest(await cargoSourceWorkerV1({kind:"fingerprint",input:[root,cwd,args,{...environment}]},signal));
 if(digest===undefined)throw invalid();
 return digest;
}

/** 🗺️ Plans a `repo cargo` command (fingerprint, class and reservation from one Cargo graph) off the scheduler event loop and waits for worker exit on cancellation.
 * @see ../🟦️.ts planScheduledCargoV1 */
export async function cargoPlanInWorkerV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal?:AbortSignal,graph?:RustGraphV1|null):Promise<CargoPlanV1>{
 const plan=await cargoSourceWorkerV1({kind:"plan",input:[root,cwd,args,{...environment}],...graph===undefined?{}:{graph}},signal) as CargoPlanV1|undefined;
 if(typeof plan!=="object"||plan===null||cargoDigest(plan.fingerprint)===undefined||typeof plan.estimate!=="object")throw invalid();
 return plan;
}
