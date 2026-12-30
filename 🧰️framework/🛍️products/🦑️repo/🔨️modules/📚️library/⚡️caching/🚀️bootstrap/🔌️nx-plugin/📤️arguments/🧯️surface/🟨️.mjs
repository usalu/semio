import {spawnSync} from "node:child_process";
import {constants} from "node:os";
import {sayBootstrapV1} from "../../../📖️texts/🟦️.ts";
import {processIdentityOfV1, processIdentityVerdictV1, readDarwinProcessStartV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

import {readLinuxProcessOwnerV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🐧️linux/🟦️.ts";
import {readWindowsProcessStartNativeV1} from "../../../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts";

/** 🕰️ Reads precise native birth data without a coarse process-table fallback. */
export function readCleanupProcessStartV1(pid,platform=process.platform){
 if(platform!==process.platform)return "unknown";
 if(platform==="linux"){const owner=readLinuxProcessOwnerV1(pid);return typeof owner==="object"&&!owner.exiting?owner.startMs:typeof owner==="string"?owner:"unknown";}
 return (platform==="darwin"?readDarwinProcessStartV1(pid,platform):platform==="win32"?readWindowsProcessStartNativeV1(pid):undefined)??"unknown";
}

const sleep=milliseconds=>new Promise(accept=>setTimeout(accept,milliseconds));

/** 🌳️ Reads the parent table of the operating system as pid-to-parent pairs. */
export function readProcessTableV1(platform=process.platform,run=spawnSync){
 const read=platform==="win32"?run("powershell",["-NoProfile","-Command","Get-CimInstance Win32_Process|ForEach-Object{\"$($_.ProcessId) $($_.ParentProcessId)\"}"],{encoding:"utf8"}):run("ps",["-A","-o","pid=,ppid="],{encoding:"utf8"});
 if(read.status!==0||typeof read.stdout!=="string")return [];
 return read.stdout.split(/\r?\n/u).flatMap(line=>{const found=/^\s*(\d+)\s+(\d+)\s*$/u.exec(line);return found?[[Number(found[1]),Number(found[2])]]:[];});
}

/** 🧬️ Collects every transitive descendant of one root from a parent table. */
export function descendantsOfV1(root,table){
 const found=new Set,pending=[root];
 while(pending.length){const parent=pending.pop();for(const [pid,ppid] of table)if(ppid===parent&&!found.has(pid)){found.add(pid);pending.push(pid);}}
 return found;
}

/** 👁️ Remembers every descendant of this task while it runs, because an orphan is reparented and no longer reaches its task through the parent table. */
export function watchDescendantsV1(root=process.pid,intervalMilliseconds=2000,read=readProcessTableV1,readStart=readCleanupProcessStartV1){
 const seen=new Map,sample=()=>{const candidates=descendantsOfV1(root,read()),observed=[];for(const pid of candidates){if(seen.has(pid))continue;const identity=processIdentityOfV1(pid,readStart);if(identity)observed.push(identity);}const confirmed=descendantsOfV1(root,read());for(const identity of observed)if(confirmed.has(identity.pid)&&processIdentityVerdictV1(identity,readStart(identity.pid,process.platform),0)==="same")seen.set(identity.pid,identity);},timer=setInterval(sample,intervalMilliseconds);timer.unref?.();
 return {seen,sample,stop:()=>clearInterval(timer)};
}

/** 🪪️ Returns only remembered processes whose birth identity remains readable and unchanged. */
export function liveDescendantsV1(seen,readStart=readCleanupProcessStartV1,platform=process.platform){
 return [...seen.values()].filter(identity=>identity.pid!==process.pid&&processIdentityVerdictV1(identity,readStart(identity.pid,platform),0)==="same").map(identity=>identity.pid);
}

/** 🔪️ Cancels only processes whose remembered birth identity still matches. */
export async function cancelDescendantsV1(seen,graceMilliseconds=5000,readStart=readCleanupProcessStartV1,platform=process.platform,end=(pid,signal)=>{if(platform==="win32")spawnSync("taskkill",["/PID",String(pid),"/F"],{stdio:"ignore"});else try{process.kill(pid,signal);}catch{}}){
 const live=()=>liveDescendantsV1(seen,readStart,platform),terminate=signal=>{for(const pid of live())if(liveDescendantsV1(new Map([[pid,seen.get(pid)]]),readStart,platform).length)end(pid,signal);};
 terminate("SIGTERM");
 for(const deadline=Date.now()+graceMilliseconds;live().length&&Date.now()<deadline;)await sleep(50);
 terminate("SIGKILL");
 for(const deadline=Date.now()+1000;live().length&&Date.now()<deadline;)await sleep(50);
 return live();
}

const describeErrorV1=error=>{const parts=[];for(let current=error,depth=0;current!==undefined&&depth<8;current=current?.cause,depth++)parts.push(current instanceof Error?current.stack??current.message:String(current));return parts.join("\n  caused by: ");};

/** 🚨️ Never swallows a failed owner task: prints task, child status and signal, the thrown error with its causes, and cancels descendants that outlive the task. */
export async function surfaceOwnerFailureV1(context,{result,error,watcher,grace}){
 const task=`${context.projectName}:${context.targetName}${context.configurationName?":"+context.configurationName:""}`;
 watcher.sample();watcher.stop();
 if(error!==undefined)sayBootstrapV1("nx.owner-task-threw",{task,error:describeErrorV1(error)},"error");
 if(result?.success===false){const status=Number.isInteger(result.code)?result.code:-1,name=status>128?Object.entries(constants.signals).find(([,number])=>number===status-128)?.[0]:undefined;sayBootstrapV1("nx.owner-task-failed",{task,status,signal:name?` (signal ${name})`:""},"error");}
 const alive=liveDescendantsV1(watcher.seen);
 if(alive.length===0)return;
 sayBootstrapV1("nx.owner-task-orphans",{task,count:alive.length,pids:alive.join(",")},"error");
 const left=await cancelDescendantsV1(watcher.seen,grace);
 if(left.length)sayBootstrapV1("nx.owner-task-orphans-left",{task,pids:left.join(",")},"error");
}
