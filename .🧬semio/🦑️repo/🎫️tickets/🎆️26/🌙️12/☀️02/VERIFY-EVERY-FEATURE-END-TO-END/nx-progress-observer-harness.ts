import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const modulePath=process.env.SEMIO_NX_PROGRESS_DRIVER;
if(!modulePath)throw Error("SEMIO_NX_PROGRESS_DRIVER must name the production Nx observer binding; see backend-progress-harness-2026-12-04.md");
const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📐️conformance");
const {runConformanceV1}=await import(pathToFileURL(resolve(base,"🏃️runner/🟦️.ts")).href);
const {driver}=await import(pathToFileURL(resolve(modulePath)).href);
if(driver?.id!=="nx"||typeof driver.prepare!=="function")throw Error("A production Nx observer driver is required");
const set=JSON.parse(await readFile(resolve(base,"📋️scenarios/🔣️.json"),"utf8"));
const scratch=resolve(import.meta.dir,"🗑️generated/nx-progress-observer");
const report=await runConformanceV1(set,["nx"],["progress"],{
 scratch,runtime:process.execPath,stubSource:await readFile(resolve(base,"🎭️stub/🟦️.ts"),"utf8"),
 signal:AbortSignal.timeout(120000),now:Date.now,progress:async stage=>console.error(stage),
 startRemote:async()=>{throw Error("Remote cache is not part of this check");},
 loadDriver:async()=>({...driver,async prepare(input){
  const session=await driver.prepare(input);
  if(typeof session.runObserved!=="function")throw Error("Production Nx session must expose runObserved(targets, options, signal, onEvent)");
  return {...session,observes:new Set([...session.observes,"progress"]),async run(targets,options,signal){
   const events=[];let active=true;
   const result=await session.runObserved(targets,options,signal,event=>{
    if(!active)throw Error("Lifecycle event arrived after the run settled");
    if(!event||!["start","end"].includes(event.kind)||typeof event.task!=="string")throw Error("Invalid lifecycle event");
    events.push({kind:event.kind,task:event.task,...(event.status===undefined?{}:{status:event.status})});
   });
   active=false;
   console.log(JSON.stringify({liveEvents:events}));
   return {...result,events};
  }};
 }})
});
console.log(JSON.stringify(report,null,2));
process.exitCode=report.failed||report.unobserved?1:0;
