import {spawnSync} from "node:child_process";

/** 🕐️ The CPU milliseconds a `ps` time column spells (`[[dd-]hh:]mm:ss[.ff]`), or `undefined` when it spells none. */
export function parseCpuTimeV1(text){
 const match=/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)$/u.exec(String(text).trim());
 if(match===null)return undefined;
 const[,days="0",hours="0",minutes,seconds]=match;
 return Math.round((((Number(days)*24+Number(hours))*60+Number(minutes))*60+Number(seconds))*1000);
}

/** 🌳️ Whether `root` lives and the CPU time of it and of every descendant, from a `ps -A -o pid=,ppid=,time=` table: `{alive:false}` when the table has no row of `root`. */
export function workerTreeOfTableV1(table,root){
 const rows=new Map(),children=new Map();
 for(const line of String(table).split(/\r?\n/u)){
  const match=/^\s*(\d+)\s+(\d+)\s+(\S+)\s*$/u.exec(line);
  if(match===null)continue;
  const row={pid:Number(match[1]),parent:Number(match[2]),cpuMs:parseCpuTimeV1(match[3])};
  rows.set(row.pid,row);children.set(row.parent,[...children.get(row.parent)??[],row.pid]);
 }
 if(!rows.has(root))return{alive:false};
 let total=0,known=true;const seen=new Set(),queue=[root];
 while(queue.length){const pid=queue.shift();if(seen.has(pid))continue;seen.add(pid);const row=rows.get(pid);if(row!==undefined){if(row.cpuMs===undefined)known=false;else total+=row.cpuMs;}queue.push(...children.get(pid)??[]);}
 return known?{alive:true,cpuMs:total}:{alive:true};
}

/** 🔬️ What the host can read about the slice worker from its last slice report (pid, phase): `undefined` when it names no worker; the table of processes is asked only on a platform whose `ps` has these columns, else the liveness and CPU stay unknown. */
export function probeSliceWorkerV1(report,table=()=>{if(process.platform==="win32")return undefined;const run=spawnSync("ps",["-A","-o","pid=,ppid=,time="],{encoding:"utf8",timeout:2000,windowsHide:true});return run.status===0?run.stdout:undefined;}){
 let parsed;try{parsed=typeof report==="string"?JSON.parse(report):report;}catch{return undefined;}
 const pid=parsed?.pid,phase=parsed?.phase?.name;
 if(!Number.isSafeInteger(pid)||pid<=0)return undefined;
 const rows=table();
 return{pid,...phase===undefined?{}:{phase:String(phase)},...rows===undefined?{}:workerTreeOfTableV1(rows,pid)};
}

/** 🧮️ What is known about a quiet slice worker, never more: `waiting` while the host grant is still waited for; `dead` when the worker's process is gone; `computing` when its CPU time (with its children) grew within `hangMilliseconds`; `hanging` when it lives and its CPU time stood still for `hangMilliseconds` or more; `unknown` otherwise (no sample yet, no probe, a platform without one). `clock` carries the last CPU sample between calls.
 * @see ./🧪️tests/🩺️worker-state/🟦️.ts */
export function workerStateV1({reservation,facts,clock,nowMs,hangMilliseconds}){
 const next=facts?.alive===true&&facts.cpuMs!==undefined?(clock===undefined||facts.cpuMs>clock.cpuMs?{cpuMs:facts.cpuMs,changedAtMs:nowMs,samples:(clock?.samples??0)+1}:{...clock,samples:clock.samples+1}):clock;
 const base={clock:next,...facts?.pid===undefined?{}:{pid:facts.pid},...facts?.phase===undefined?{}:{phase:facts.phase},...next===undefined?{}:{cpuMs:next.cpuMs}};
 if(reservation!==undefined&&reservation.granted===undefined&&reservation.wait!==undefined)return{state:"waiting",...base};
 if(facts?.alive===false)return{state:"dead",...base};
 if(facts?.alive===true&&next!==undefined&&next.samples>=2){
  const still=nowMs-next.changedAtMs;
  return{state:still>=hangMilliseconds?"hanging":"computing",...base,stillMs:still};
 }
 return{state:"unknown",...base};
}

/** 📣️ The notice a worker state sends with the progress line: its text key and the facts its text names (seconds quiet, process, phase, CPU seconds). */
export function workerNoticeOfStateV1(state,quietSeconds){
 return{key:state.state==="unknown"?"worker-quiet":"worker-"+state.state,used:0,budget:0,limit:quietSeconds,pid:state.pid??0,phase:state.phase??"-",cpu:state.cpuMs===undefined?0:Math.round(state.cpuMs/1000),still:state.stillMs===undefined?0:Math.round(state.stillMs/1000)};
}
