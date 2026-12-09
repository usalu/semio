import {spawn} from "node:child_process";
import {incrementalChildEnvironmentV1} from "../../../🏃️runner/🟦️.ts";
import {FANOUT_POLICY_V1,fanOutParseV1,fanOutV1,type FanOutReportV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

/** 📮️ What the report needs from the host: the metadata text (a file or `cargo metadata`), progress and the cancellation check. */
export type FanOutPortsV1=Readonly<{metadata(signal:AbortSignal):Promise<string>;progress(stage:string):void|Promise<void>;check():void;signal:AbortSignal}>;

/** 🏃️ Reads the metadata, parses it and computes the fan-out of one crate; progress is reported before every step and a cancellation stops before the next one. */
export async function runFanOutV1(crate:string,ports:FanOutPortsV1):Promise<FanOutReportV1>{
 ports.check();await ports.progress("metadata");
 const text=await ports.metadata(ports.signal);
 ports.check();await ports.progress("parse");
 const metadata=fanOutParseV1(text);
 ports.check();await ports.progress("fan-out");
 return fanOutV1(metadata,crate);
}

/** 🧵️ The real `cargo metadata` through the repo ingress: the child is stopped with the signal and the declared timeout and its output is kept up to the declared bound; a failing run is refused with the tail of its error output. */
export function fanOutSpawnV1(command:string,script:string,root:string,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal):Promise<string>{
 return new Promise((resolve,reject)=>{
  const child=spawn(command,[script,"repo",...FANOUT_POLICY_V1.metadataArguments],{cwd:root,env:incrementalChildEnvironmentV1(environment,{}),stdio:["ignore","pipe","pipe"],windowsHide:true}),out:Buffer[]=[],err:Buffer[]=[];let size=0,stopped=false;
  const stop=()=>{stopped=true;try{child.kill("SIGTERM");}catch{}},timer=setTimeout(stop,FANOUT_POLICY_V1.timeoutMilliseconds);
  signal.addEventListener("abort",stop,{once:true});
  child.stdout.on("data",(chunk:Buffer)=>{if(size<FANOUT_POLICY_V1.maximumOutputBytes){out.push(chunk);size+=chunk.length;}});
  child.stderr.on("data",(chunk:Buffer)=>{err.push(chunk);});
  child.on("error",error=>{clearTimeout(timer);reject(error);});
  child.on("close",code=>{clearTimeout(timer);signal.removeEventListener("abort",stop);if(code===0&&!stopped)resolve(Buffer.concat(out).toString("utf8"));else reject(refuseBuildV1("failed","incremental.cargo-metadata",{value:String(stopped?"stopped":`exit ${code}`),Buffer:String(Buffer.concat(err).toString("utf8").trim().split("\n").slice(-2).join(" | ").slice(0,300))}));});
 });
}
