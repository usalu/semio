import {spawnSync} from "node:child_process";
import {processIdentityVerdictV1} from "../../../../🔖️identity/🟦️.ts";
import {readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import {parseProcessTableV1,treePidsV1} from "../../📡️sampling/🟦️.ts";
import type {HostGrantV1} from "../../📏️decision/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;

/** 🫙️ The resident processes of the machine and whether the process at a grant's pid is still the one that was admitted. */
export type ResidentTreePortsV1=Readonly<{table:()=>readonly Readonly<{pid:number;parent:number;rssKilobytes:number}>[]|undefined;same:(grant:Pick<HostGrantV1,"pid"|"startMs">)=>boolean}>;

let cached:Readonly<{atMs:number;rows:ReturnType<typeof parseProcessTableV1>|undefined}>|undefined;

function readTableV1():ReturnType<typeof parseProcessTableV1>|undefined{
 if(process.platform==="win32")return undefined;
 const atMs=performance.now();
 if(cached!==undefined&&atMs-cached.atMs<policy.tableMilliseconds)return cached.rows;
 const run=spawnSync("ps",["-A","-o","pid=,ppid=,rss="],{encoding:"utf8",timeout:policy.timeoutMilliseconds,maxBuffer:policy.outputBytes});
 cached={atMs,rows:run.status===0?parseProcessTableV1(run.stdout):undefined};
 return cached.rows;
}

const systemPorts:ResidentTreePortsV1={table:readTableV1,same:grant=>grant.startMs!==undefined&&grant.startMs>0&&processIdentityVerdictV1({pid:grant.pid,startMs:grant.startMs},readProcessStartV1(grant.pid,process.platform))==="same"};

/**
 * 🫙️ Gives every grant without a measurement the resident megabytes of its own process tree (`residentMegabytes`), so the decision charges the larger of its booking and that tree and never the sum: the tree is already missing from the available memory. A tree counts only when the process at the pid is certainly the admitted one (pid and start time); processes of another grant's tree are left to that grant, and a grant below a measured grant is skipped because that measurement already holds it. Without a table or an identity the grants stay as they are and are charged their booking.
 * @see ./🧪️tests/🐍️.py
 */
export function withResidentGrantTreesV1(grants:readonly HostGrantV1[],ports:ResidentTreePortsV1=systemPorts):HostGrantV1[]{
 const unmeasured=(grant:HostGrantV1)=>grant.observedMegabytes===null&&grant.footprintUnknown!==true&&grant.nestedIn===undefined&&grant.lentSinceMs===undefined;
 if(!grants.some(unmeasured))return [...grants];
 const rows=ports.table();
 if(rows===undefined)return [...grants];
 const parents=new Map(rows.map(row=>[row.pid,row.parent] as const)),sizes=new Map(rows.map(row=>[row.pid,row.rssKilobytes] as const)),holders=new Set(grants.map(grant=>grant.pid)),measured=new Set(grants.filter(grant=>!unmeasured(grant)).map(grant=>grant.pid)),credited=new Set<number>();
 const belowMeasured=(pid:number)=>{for(let at:number|undefined=pid,steps=0;at!==undefined&&at>1&&steps<policy.maximumDepth;at=parents.get(at),steps++)if(measured.has(at))return true;return false;};
 return grants.map(grant=>{
  if(!unmeasured(grant)||credited.has(grant.pid)||belowMeasured(grant.pid)||!ports.same(grant))return grant;
  credited.add(grant.pid);
  const members=treePidsV1(rows,grant.pid,{attached:[],excluded:holders});
  return members.length===0?grant:{...grant,residentMegabytes:Math.floor(members.reduce((sum,pid)=>sum+(sizes.get(pid)??0),0)/1024)};
 });
}
