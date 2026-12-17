import {noticeLanguagesV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {readFleetMachineV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readFleetBlockersV1} from "../🟦️.ts";

/** ▶️ Runs `repo fleet why-not-ready [<worker>] [--json]`: one line per worker with its first blocker (retired, probation, credential, no record, refusal, disk, memory, stage) read from the fleet store, in the language asked for (both when none is chosen), or one JSON document with both translations. Exit 0 when every named worker is ready, 1 when one is not, 2 without a fleet store or for a worker the store does not know.
 * @see ../🔣️.json */
export async function runFleetWhyNotReadyCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,own:Readonly<{storeRoot?:string;nowMs?:number}>={}):Promise<number>{
 const words=args.filter((word,at)=>!word.startsWith("-")&&args[at-1]!=="--language"),worker=words[0];
 const storeRoot=own.storeRoot??readFleetMachineV1(root)?.storeRoot??environment.SEMIO_STORE_ROOT;
 const languages=noticeLanguagesV1(["en","de"] as const,environment,args),json=args.includes("--json");
 const empty=(error:"no-store"|"no-workers"|"unknown-worker",text:Readonly<Record<"en"|"de",string>>):2=>{
  if(json)write(JSON.stringify({version:1,workers:[],error}));
  else for(const language of languages)write(text[language]);
  return 2;
 };
 if(storeRoot===undefined)return empty("no-store",{en:"No fleet store is configured on this machine.",de:"Auf dieser Maschine ist kein Flottenspeicher eingerichtet."});
 const workers=readFleetBlockersV1({storeRoot,nowMs:own.nowMs??Date.now(),...worker===undefined?{}:{worker}});
 if(workers.length===0)return empty(worker===undefined?"no-workers":"unknown-worker",{
  en:`No worker${worker===undefined?"":` named ${worker}`} is known to the fleet store.`,
  de:`Dem Flottenspeicher ist kein Worker${worker===undefined?"":` namens ${worker}`} bekannt.`,
 });
 if(json)write(JSON.stringify({version:1,workers}));
 else for(const row of workers)for(const language of languages)write(row[language]);
 return workers.every(row=>row.kind==="ready")?0:1;
}
