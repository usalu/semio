/** 📜️ `bun 📜️script.ts [--root <dir>] [--rows <file>] [--json]`: the table of what the hub would do with the announced rows, or with rows of a file (`[{"machine","path","sha256","bytes"}]`), judged like a turn of the hub. It only reads.
 * @see ./🗄️hub/🟦️.ts */
import {readFileSync} from "node:fs";
import {courierHubPortsV1,courierMachineV1} from "./🔌️adapters/🟦️.ts";
import {courierHubStateV1,courierHubTurnV1} from "./🗄️hub/🟦️.ts";

/** 🚪️ Runs the command and answers its exit code; importing this file does nothing. */
export async function runCourierCliV1(args:readonly string[],_environment:NodeJS.ProcessEnv,write:(line:string)=>void=line=>console.log(line)):Promise<number>{
 const argument=(name:string):string|undefined=>{const at=args.indexOf(name);return at<0?undefined:args[at+1];};
 const root=argument("--root")??process.cwd(),machine=courierMachineV1(root),file=argument("--rows");
 if(machine===undefined){console.error(".cache/f/machine.json: originId, storeRoot");return 2;}
 const rows=file===undefined?undefined:(JSON.parse(readFileSync(file,"utf8")) as {machine:string;path:string;sha256:string;bytes:number}[]).map(row=>({origin:row.machine,path:row.path,sha256:row.sha256,bytes:row.bytes}));
 const hub=courierHubPortsV1(root,machine.store,machine.origin,()=>{},()=>{});
 const judged=await courierHubTurnV1({...hub,rows,take:false,keeps:false,publish:undefined,record:undefined},courierHubStateV1(),Date.now());
 if(args.includes("--json"))write(JSON.stringify({version:1,rows:judged}));
 else{
  write(["machine","path","sha256","verdict","reason","namedBy","elsewhere","proposal"].join("\t"));
  for(const row of judged)write([row.machine,row.path,row.sha256,row.verdict,row.reason,row.namedBy?.join(",")??"?",(row.elsewhere??[]).filter(other=>other.state!=="absent").map(other=>`${other.machine}:${other.why??other.state}${other.sha256?`:${other.sha256.slice(0,12)}`:""}`).join(","),row.proposal===undefined?"":`${row.proposal.machine}:${row.proposal.sha256.slice(0,12)}`].join("\t"));
 }
 return 0;
}

if(import.meta.main)process.exitCode=await runCourierCliV1(process.argv.slice(2),process.env);
