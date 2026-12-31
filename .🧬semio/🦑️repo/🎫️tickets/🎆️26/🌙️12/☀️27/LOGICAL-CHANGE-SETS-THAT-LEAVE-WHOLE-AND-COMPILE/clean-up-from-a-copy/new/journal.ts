import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {appendWardenJournalLineV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📓️alarms/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.$defs.Policy.const;
export type CollectorRemovalV1=Readonly<{path:string;bytes:number|null;area:string;why:string;count?:number}>;

/** 📒️ Where the collector journal of the machine lives: beside its capacity ledger, never in a checkout. */
export function collectorJournalPathV1(environment:Readonly<Record<string,string|undefined>>=process.env):string{return join(hostCapacityDirectoryV1(environment),policy.file);}

/** 📒️ Records what a collector removed, why, from which checkout and on whose behalf, in a journal of bounded size; a journal that cannot be written never stops a collection. */
export function recordCollectorRemovalsV1(checkout:string,removals:readonly CollectorRemovalV1[],environment:Readonly<Record<string,string|undefined>>=process.env,bounds:Readonly<{maximumBytes:number;retainBytes:number}>=policy):void{
 try{
  const file=collectorJournalPathV1(environment),agent=policy.agentEnvironment.map(name=>environment[name]).find(value=>value!==undefined&&value!=="");
  mkdirSync(hostCapacityDirectoryV1(environment),{recursive:true});
  for(const row of removals)appendWardenJournalLineV1(file,JSON.stringify({version:1,atMs:Date.now(),path:row.path.slice(0,2048),bytes:row.bytes,area:row.area.slice(0,128),why:row.why.slice(0,256),...row.count===undefined?{}:{count:row.count},by:(agent??process.argv.slice(2).join(" ")).slice(0,256),pid:process.pid,parentPid:process.ppid,checkout})+"\n",bounds.maximumBytes,bounds.retainBytes);
 }catch{}
}
