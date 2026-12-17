import {mkdirSync,renameSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import {workerData} from "node:worker_threads";
import {sidecarFileEventGateV1,sidecarWriteEventsV1} from "../../../📉️file-events/🟦️.ts";

/** 🧵️ The heartbeat thread of the readiness supervisor: every `intervalMilliseconds` it writes `{version, pid, atMs, loopAgeMs}` (tmp + rename) to the local beat file, where `loopAgeMs` is how long ago the event loop of the main thread last ticked (read from the shared clock). It owns no work, so a main thread that is blocked, busy or starved by the machine never silences it; only a stopped or starved process does.
 * @see ../🟦️.ts */
const {file,pid,shared,intervalMilliseconds}=workerData as {file:string;pid:number;shared:SharedArrayBuffer;intervalMilliseconds:number};
const clock=new BigInt64Array(shared),gate=sidecarFileEventGateV1("role","ready"),beat=():void=>{
 try{
  if(!gate.allow(sidecarWriteEventsV1))return;
  const atMs=Date.now(),loopAgeMs=Math.max(0,atMs-Number(Atomics.load(clock,0))),temporary=`${file}.${pid}.tmp`;
  mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,pid,atMs,loopAgeMs}));renameSync(temporary,file);
 }catch{}
};
beat();setInterval(beat,intervalMilliseconds);
