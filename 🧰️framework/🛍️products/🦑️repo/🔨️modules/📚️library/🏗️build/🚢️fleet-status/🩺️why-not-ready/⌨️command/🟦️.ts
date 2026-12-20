import {availableParallelism,loadavg} from "node:os";
import schema from "../🔣️.json" with {type:"json"};
import {noticeLanguagesV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {readFleetMachineV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {FleetObservationError,createFleetSchedulerFallbackV1,fleetBlockerErrorTextV1,fleetBlockerExitV1,fleetSchedulerDeadlineV1,observeFleetSchedulerV1,readFleetBlockersV1,type FleetBlockerErrorV1} from "../🟦️.ts";
import type {fleetSchedulerRosterV1,OffloadAdmissionPortsV1} from "../../../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";

/** ▶️ Runs `repo fleet why-not-ready [<worker>] [--json]`: one line per worker with its first setup blocker, in the selected language or both, or one JSON document with both translations and source timestamps. Exit 0 when current records report all selected workers ready, 1 when a blocker is present, and 2 when the requested observation cannot be made.
 * @see ../🔣️.json */
export async function runFleetWhyNotReadyCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,own:Readonly<{storeRoot?:string;nowMs?:number;scheduler?:typeof fleetSchedulerRosterV1;ports?:OffloadAdmissionPortsV1}>={}):Promise<number>{
 const words=args.filter((word,at)=>!word.startsWith("-")&&args[at-1]!=="--language"),worker=words[0];
 const storeRoot=own.storeRoot??readFleetMachineV1(root)?.storeRoot??environment.SEMIO_STORE_ROOT;
 const languages=noticeLanguagesV1(["en","de"] as const,environment,args),json=args.includes("--json");
 const empty=(error:FleetBlockerErrorV1):2=>{
  if(json)write(JSON.stringify({version:1,workers:[],error}));
  else for(const language of languages)write(fleetBlockerErrorTextV1(error,language,worker));
  return 2;
 };
 if(storeRoot===undefined)return empty("no-store");
 let workers:ReturnType<typeof readFleetBlockersV1>;
 try{workers=readFleetBlockersV1({storeRoot,...own.nowMs===undefined?{}:{nowMs:own.nowMs},...worker===undefined?{}:{worker}});}
 catch(error){
  if(!(error instanceof FleetObservationError))throw error;
  return empty(error.code);
 }
 if(workers.length===0)return empty(worker===undefined?"no-workers":"unknown-worker");
 workers=await observeFleetSchedulerV1(workers,async()=>{
  const observe=own.scheduler??(await import("../../../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts")).fleetSchedulerRosterV1;
  let answer:Awaited<ReturnType<typeof fleetSchedulerRosterV1>>={state:"unavailable"};
  for(let attempt=0;attempt<schema.policy.scheduler.attempts;attempt++){
   const timeoutMilliseconds=own.ports?.fleet?.timeoutMilliseconds??fleetSchedulerDeadlineV1(loadavg()[0]!/Math.max(1,availableParallelism()),attempt);
   answer=await observe({...environment,SEMIO_WORKSPACE_ROOT:root},{...own.ports,fleet:{...own.ports?.fleet,observeOnly:true,timeoutMilliseconds}});
   if(answer.state!=="unavailable")return answer;
  }
  return answer;
 },own.nowMs===undefined?Date.now:()=>own.nowMs!,createFleetSchedulerFallbackV1({root,storeRoot}));
 if(json)write(JSON.stringify({version:1,workers}));
 else for(const row of workers)for(const language of languages)write(row[language]);
 return fleetBlockerExitV1(workers);
}
