/** 🫀️ Whether the process a persisted record names still is that process: the one liveness function of the fleet gate (`replicaPid`, daemon facts, restart, rebaseline). A bare pid never decides, because Windows reuses pids and a terminated process stays visible to `kill(pid, 0)` while another one holds a handle: the verdict is the pid plus the creation time of the process (and its image when the record has no creation time). Node built-ins only; the boot program carries a twin (`holderAliveV1` of `🥾️entry/🟨️.mjs`), and `🧪️tests/🫀️holder.test.ts` proves that both answer the cases of `🧫️fixtures/🫀️holder.json` alike.
 * @see https://learn.microsoft.com/windows/win32/cimwin32prov/win32-process
 * @see https://man7.org/linux/man-pages/man1/ps.1.html */
import {spawnSync} from "node:child_process";
import {closeSync,constants as fsConstants,fstatSync,openSync,readFileSync,statSync} from "node:fs";

/** 📐️ The tolerances of the verdict: the creation times of the record and of the table may differ by `toleranceMilliseconds`; a lock that nobody wrote for `heartbeatStaleMilliseconds` is no live daemon's (the daemon touches it every few seconds); the image of a holder without creation time must be one of `images`. */
export const holderPolicyV1=Object.freeze({toleranceMilliseconds:3000,heartbeatStaleMilliseconds:60000,readTimeoutMilliseconds:8000,images:/^(bun|node|repo|deno)(\.exe)?$/iu});

const MONTHS=["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];

/** 🧮️ The creation time in ms and the image of one `ps -o lstart= -o comm=` row, `null` when it is not that shape. */
export function holderParsePsV1(text){
 const found=/^\s*[A-Za-z]{3}\s+([A-Za-z]{3})\s+(\d{1,2})\s+(\d{2}):(\d{2}):(\d{2})\s+(\d{4})\s+(.*\S)\s*$/u.exec(text),month=found===null?-1:MONTHS.indexOf(found[1]);
 return month<0?null:{startMs:Date.UTC(Number(found[6]),month,Number(found[2]),Number(found[3]),Number(found[4]),Number(found[5])),image:found[7].split("/").at(-1)};
}

/** 🕰️ The creation time and image of one process from the operating system: `{startMs,image}`, `"gone"` when the table has no such process, `"unknown"` when it could not be read in time. */
export function holderReadV1(pid,platform=process.platform,run=spawnSync){
 const timeout=holderPolicyV1.readTimeoutMilliseconds;
 try{
  if(platform==="win32"){
   const out=run("powershell.exe",["-NoProfile","-NonInteractive","-Command",`$p = Get-CimInstance Win32_Process -Filter 'ProcessId=${pid}'; if ($null -eq $p -or $null -eq $p.CreationDate) { 'gone' } else { "$(([DateTimeOffset]$p.CreationDate).ToUnixTimeMilliseconds())|$($p.Name)" }`],{encoding:"utf8",windowsHide:true,timeout});
   if(out.status!==0)return "unknown";
   const text=String(out.stdout).trim();
   if(text==="gone")return "gone";
   const [start,...name]=text.split("|"),startMs=Number(start);
   return Number.isFinite(startMs)&&startMs>0?{startMs,image:name.join("|")}:"unknown";
  }
  const out=run("ps",["-p",String(pid),"-o","lstart=","-o","comm="],{encoding:"utf8",timeout,env:{...process.env,LC_ALL:"C",TZ:"UTC0"}});
  if(out.error!==undefined||out.status===null)return "unknown";
  const row=String(out.stdout).split("\n").map(holderParsePsV1).find(value=>value!==null);
  return row??(out.status===1&&String(out.stderr).trim()===""?"gone":"unknown");
 }catch{return "unknown";}
}

/** ⚖️ The pure verdict of a record `{pid,startMs?}` against one read: `alive` (same creation time, or without one an accepted image), `gone`, `foreign` (the pid belongs to another process now) or `unknown`. */
export function holderVerdictV1(record,seen,policy=holderPolicyV1){
 if(seen==="gone"||seen==="unknown")return seen;
 if(Number.isSafeInteger(record.startMs)&&record.startMs>0)return Math.abs(seen.startMs-record.startMs)<=policy.toleranceMilliseconds?"alive":"foreign";
 return policy.images.test(seen.image??"")?"alive":"foreign";
}

/** 🫀️ Whether the holder `{pid,startMs?}` lives: its pid exists, and the table says the same process. A `gone` or `foreign` holder is absent. An unreadable table frees nothing while the record is fresh (`ageMs` at most `heartbeatStaleMilliseconds`, or not given), and frees a record that nobody wrote for longer. `ports` (`exists`, `read`, `platform`) replace the process table for tests. */
export function holderAliveV1(record,ports={}){
 const pid=record?.pid;
 if(!Number.isSafeInteger(pid)||pid<1)return false;
 const exists=ports.exists??(value=>{try{process.kill(value,0);return true;}catch(error){return error?.code==="EPERM";}});
 if(!exists(pid))return false;
 const verdict=holderVerdictV1(record,(ports.read??(value=>holderReadV1(value,ports.platform)))(pid));
 return verdict==="alive"||verdict==="unknown"&&(ports.ageMs===undefined||ports.ageMs<=holderPolicyV1.heartbeatStaleMilliseconds);
}

/** 🔒️ The single-instance lock of a worktree, read without ever blocking (a FIFO or a device would block a plain read): `{state,pid,startMs,ageMs,alive}` with `state` `absent`, `record`, `invalid`, `not-regular` or `unreadable`; `alive` is `holderAliveV1` of the record and is `false` for every state but `record`. */
export function holderOfLockV1(file,ports={}){
 let handle;
 try{
  handle=openSync(file,fsConstants.O_RDONLY|(fsConstants.O_NONBLOCK??0));
  const info=fstatSync(handle);
  if(!info.isFile())return {state:"not-regular",pid:null,startMs:null,ageMs:null,alive:false};
  const value=JSON.parse(readFileSync(handle,"utf8")),ageMs=Math.max(0,(ports.now??Date.now)()-statSync(file).mtimeMs);
  if(!Number.isSafeInteger(value?.pid)||value.pid<1)return {state:"invalid",pid:null,startMs:null,ageMs,alive:false};
  const startMs=Number.isSafeInteger(value.startMs)&&value.startMs>0?value.startMs:null;
  return {state:"record",pid:value.pid,startMs,ageMs,alive:holderAliveV1({pid:value.pid,startMs},{...ports,ageMs})};
 }catch(error){return {state:error?.code==="ENOENT"?"absent":"unreadable",pid:null,startMs:null,ageMs:null,alive:false};}
 finally{if(handle!==undefined)try{closeSync(handle);}catch{}}
}
