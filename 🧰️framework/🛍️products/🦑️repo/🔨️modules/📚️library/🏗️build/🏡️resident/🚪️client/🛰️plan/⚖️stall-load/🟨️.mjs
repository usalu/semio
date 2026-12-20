import {execFile} from "node:child_process";
import {availableParallelism,loadavg} from "node:os";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⚖️ The authored bounds of the stall limit under load.
 * @see ./🧬️schema/🔣️.json */
export const STALL_LOAD_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

/** 🔥️ The load of this machine per core: the one-minute load average over the logical cores, `0` where the platform has none. */
export function startLoadPerCoreV1(load=loadavg(),cores=availableParallelism()){
 const value=load[0]/Math.max(1,cores);
 return Number.isFinite(value)&&value>0?value:0;
}

/** ⚖️ The silence a starting service may keep before it counts as stalled: the base times the load per core above one (like `offloadStatusMillisecondsV1`), bounded by the policy, never below the base.
 * @see ./🧬️schema/🔣️.json */
export function stallLimitMillisecondsV1(baseMilliseconds,loadPerCore,policy=STALL_LOAD_POLICY_V1){
 const factor=Math.max(1,Number.isFinite(loadPerCore)?loadPerCore:1);
 return Math.max(baseMilliseconds,Math.min(policy.maximumMilliseconds,Math.ceil(baseMilliseconds*factor)));
}

/** 🕒️ Reads the processor time of `ps -o time=` (`[[dd-]hh:]mm:ss[.ff]`) in milliseconds, `null` for text that is none. */
export function cpuTimeMillisecondsV1(text){
 const found=/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)$/u.exec(text);
 return found===null?null:Math.round((((Number(found[1]??0)*24+Number(found[2]??0))*60+Number(found[3]))*60+Number(found[4]))*1000);
}

/** 🌲️ The processor time in milliseconds that the process `root` and everything below it has spent, from the table `pid ppid time` that `ps` prints; `null` when `root` is not in the table. */
export function treeCpuMillisecondsV1(text,root){
 const children=new Map(),times=new Map();
 for(const line of text.split("\n")){
  const found=/^\s*(\d+)\s+(\d+)\s+(\S+)\s*$/u.exec(line),spent=found===null?null:cpuTimeMillisecondsV1(found[3]);
  if(found===null||spent===null)continue;
  const pid=Number(found[1]),parent=Number(found[2]);
  times.set(pid,spent);children.set(parent,[...children.get(parent)??[],pid]);
 }
 if(!times.has(root))return null;
 let total=0;const seen=new Set(),open=[root];
 for(let pid=open.pop();pid!==undefined;pid=open.pop()){
  if(seen.has(pid))continue;
  seen.add(pid);total+=times.get(pid)??0;open.push(...children.get(pid)??[]);
 }
 return total;
}

const runTableV1=(policy)=>new Promise((resolve,reject)=>{
 execFile(policy.table.command,policy.table.arguments,{timeout:policy.cpuTimeoutMilliseconds,windowsHide:true,maxBuffer:33554432},(error,stdout)=>error?reject(error):resolve(String(stdout)));
});

/** 🌲️ Reads the processor time of the tree below `pid` from the process table; `null` where the platform has no such table, the table cannot be read in time or `pid` is gone. */
export async function readTreeCpuMillisecondsV1(pid,{platform=process.platform,policy=STALL_LOAD_POLICY_V1,run=runTableV1}={}){
 if(!policy.platforms.includes(platform)||!Number.isSafeInteger(pid)||pid<=0)return null;
 try{return treeCpuMillisecondsV1(await run(policy),pid);}catch{return null;}
}

/** 💓️ Watches the processor time of the process tree of a starting service: every call says whether the tree spent `cpuProgressMilliseconds` more since the last time it said yes. The table is read in the background at most every `cpuProbeMilliseconds`, so a call never waits for a loaded host; a new pid starts a new baseline.
 * @see ./🧬️schema/🔣️.json */
export function createCpuProgressV1({pid,read=readTreeCpuMillisecondsV1,now=()=>performance.now(),policy=STALL_LOAD_POLICY_V1}){
 let known,baseline,probing=false,probedAt=-Infinity,moved=false;
 return()=>{
  const current=pid();
  if(!Number.isSafeInteger(current)||current<=0)return false;
  if(current!==known){known=current;baseline=undefined;moved=false;}
  if(!probing&&now()-probedAt>=policy.cpuProbeMilliseconds){
   probing=true;probedAt=now();
   Promise.resolve(read(current)).then(spent=>{
    if(spent===null||current!==known)return;
    if(baseline===undefined||spent<baseline)baseline=spent;
    else if(spent-baseline>=policy.cpuProgressMilliseconds){baseline=spent;moved=true;}
   },()=>undefined).finally(()=>{probing=false;});
  }
  const answer=moved;moved=false;return answer;
 };
}
