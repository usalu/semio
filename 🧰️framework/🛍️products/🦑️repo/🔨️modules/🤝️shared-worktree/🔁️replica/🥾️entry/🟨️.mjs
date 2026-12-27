#!/usr/bin/env bun
import {spawn,spawnSync} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {promises as fs,statfsSync,closeSync,constants as fsConstants,fstatSync,openSync,chmodSync,copyFileSync,existsSync,linkSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,truncateSync,writeFileSync} from "node:fs";
import {cpus,homedir,loadavg,tmpdir} from "node:os";
import {basename,dirname,extname,join,posix,relative,resolve,sep,win32} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {Worker} from "node:worker_threads";

/** 📸️ The bytes of this program as they were loaded, read before the first await (the import below can take seconds under load): the installer compares the source directory with them, because a file replaced after the load belongs to another version than the constants in memory. */
const loadedProgramV1=readFileSync(fileURLToPath(import.meta.url));
/** 💽️ The statfs reader beside this program, or none when an older boot channel stages the three boot files alone: then the free bytes come from the host call directly and the installer takes the reader from the sealed snapshot that holds this program (`sealedTreeV1`). */
const reader=await import("./💽️statfs/🟨️.mjs").catch(()=>import("../../../../../../🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs")).catch(()=>undefined);
const statfsReaderFileV1=reader?.statfsReaderFileV1;
/** 🫀️ The one liveness function of the fleet gate (`🫀️holder/🟨️.mjs` of the mesh folder), read from the installed gate of this machine, else from the source tree of this program; `undefined` when neither holds it, and then a lock counts as held only while its heartbeat is fresh.
 * @see ../🧷️sidecars/🕸️mesh/🫀️holder/🟨️.mjs */
const holder=await (async()=>{
 const gate=process.env.SEMIO_FLEET_MESH_DIR??join(entryDirectoryV1(),"..","mesh");
 for(const url of [pathToFileURL(join(gate,"🫀️holder","🟨️.mjs")).href,new URL("../🧷️sidecars/🕸️mesh/🫀️holder/🟨️.mjs",import.meta.url).href])try{return await import(url);}catch{}
 return undefined;
})();
const closure=await import("./🧩️gate-closure/🟨️.mjs").catch(()=>import("../🧷️sidecars/🕸️mesh/🧩️gate-closure/🟨️.mjs"));
/** 🧩️ The one module of the import closure of the gate (`🧩️gate-closure/🟨️.mjs` of the mesh folder), installed beside this program like the statfs reader; the closure functions are its own, re-exported here.
 * @see ../🧷️sidecars/🕸️mesh/🧩️gate-closure/🟨️.mjs */
export const {gateCompanionsV1,gateClosureV1}=closure;
const {gateClosureRowsV1,installGateClosureV1,gateClosureFileV1}=closure;
const statfsFreeBytesSyncV1=reader?.statfsFreeBytesSyncV1??(path=>{const row=statfsSync(path);return Number(row.bavail)*Number(row.bsize);});

/** 🔢️ Version of the installed boot program, which moves forward only after its own self-test. */
export const bootVersionV1=57;

/** 🪵️ The policy of the service log: every line carries its UTC time, and the log file that the service manager writes (`darwin`: `~/Library/Logs/semio-fleet-replica.log`) is cut by copy and truncate once it exceeds `maximumBytes` (the manager keeps its append handle), keeping `keep` older copies as `<file>.1` ... `<file>.<keep>`; checked every `intervalMilliseconds`. Declared in the entry schema (`Log`), pinned by its test.
 * @see ./🧬️schema/🔣️.json */
export const logPolicyV1=Object.freeze({maximumBytes:16777216,keep:3,intervalMilliseconds:60000,files:Object.freeze({darwin:Object.freeze(["Library","Logs","semio-fleet-replica.log"])})});

/** 🕰️ One log line with its UTC time (`2026-12-11T01:23:39.000Z text`). */
export const stampLineV1=(now,line)=>`${new Date(now).toISOString()} ${line}`;

/** 🧵️ Cuts a byte stream into lines and writes each with its time; an unfinished line waits for its end or for `flush`. */
export function stampedWriterV1(write,now=Date.now){
 let rest="";
 return{push(chunk){rest+=String(chunk);const lines=rest.split("\n");rest=lines.pop();for(const line of lines)write(stampLineV1(now(),line.replace(/\r$/u,""))+"\n");},flush(){if(rest!==""){write(stampLineV1(now(),rest)+"\n");rest="";}}};
}

/** ♻️ Cuts one log file when it exceeds the policy: older copies move up (`.N` is dropped), the file is copied to `.1` and truncated in place. Answers whether it cut; a missing file or a failure answers false, never throws. */
export function rotateLogV1(file,policy=logPolicyV1,io={statSync,copyFileSync,truncateSync,renameSync,rmSync,existsSync}){
 try{
  if(io.statSync(file).size<=policy.maximumBytes)return false;
  io.rmSync(`${file}.${policy.keep}`,{force:true});
  for(let index=policy.keep-1;index>=1;index--)if(io.existsSync(`${file}.${index}`))io.renameSync(`${file}.${index}`,`${file}.${index+1}`);
  io.copyFileSync(file,`${file}.1`);io.truncateSync(file,0);
  return true;
 }catch{return false;}
}

/** 🛡️ Starts the periodic cut of the service log of this platform; returns the timer so that a stop can clear it. */
export function startLogRotationV1(policy=logPolicyV1,platform=process.platform,home=homedir()){
 const parts=policy.files[platform];if(parts===undefined)return undefined;
 const file=join(home,...parts),timer=setInterval(()=>{rotateLogV1(file,policy);},policy.intervalMilliseconds);
 timer.unref();rotateLogV1(file,policy);return timer;
}

/** 🧭️ Where the module lives below the repository root. */
export const moduleRelativeV1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";

const sha=data=>createHash("sha256").update(data).digest("hex");
const text=error=>error instanceof Error?error.message:String(error);
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const writeAtomic=(file,body)=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;try{writeFileSync(temporary,body);renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}};
const readJsonBoundedV1=async(file,milliseconds)=>{try{return JSON.parse(await timed(fs.readFile(file,"utf8"),milliseconds));}catch{return undefined;}};
const timed=(work,milliseconds)=>new Promise((done,fail)=>{const timer=setTimeout(()=>{fail(Error(`no answer within ${milliseconds} ms`));},milliseconds);work.then(value=>{clearTimeout(timer);done(value);},error=>{clearTimeout(timer);fail(error);});});
const pause=(milliseconds,signal)=>new Promise(done=>{if(signal.aborted)return done();const finish=()=>{clearTimeout(timer);signal.removeEventListener("abort",finish);done();},timer=setTimeout(finish,milliseconds);signal.addEventListener("abort",finish,{once:true});});
const ownSha=(()=>{try{return sha(readFileSync(fileURLToPath(import.meta.url)));}catch{return undefined;}})();
const directedFile=root=>join(root,".cache","f","boot","directed-restart.json");
const handledFile=root=>join(root,".cache","f","boot","directed-handled.json");
/** 🧭️ The marker of a receive-only restart (`mode` `rebaseline` of an order), written before the daemon stops and read and removed by the replica; the twin of the one of `../🛟️supervisor/🟦️.ts`. */
const rebaselineFile=root=>join(root,".cache","f","boot","rebaseline.json");

/** 🏠️ The marker of an order to adopt the code of the store (`mode` `adopt-store` of an order), written before the daemon stops and consumed by the next boot cycle, which then starts no code of the worktree (`../🛟️supervisor/🟦️.ts` writes the same file). */
const adoptStoreFile=root=>join(root,".cache","f","boot","adopt-store.json");
const envMs=(environment,name,fallback,minimum)=>{const value=Number(environment[name]);return Number.isFinite(value)&&value>=minimum?value:fallback;};
const directiveKeys=["version","originId","by","sequence","wallMs","reason","drainMs","mode"];

/** 🔎️ The verdict on the content of an order file for the boot stage (`SupervisorDirective` of the supervisor schema; twin of `directiveVerdictV1` in `../🛟️supervisor/🟦️.ts` and `directive_verdict` of its Rust crate, all three play the same fixture rows): `idle` when there is no file or its sequence was handled, `refused` when it is no closed order (`shape`) or names another origin (`origin`), else `due`.
 * @see ../🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json `directive` */
export function directiveVerdictV1(value,originId,handled){
 if(value===undefined)return {kind:"idle"};
 if(typeof value!=="object"||value===null||Array.isArray(value))return {kind:"refused",why:"shape"};
 const count=(item,low,high)=>typeof item==="number"&&Number.isInteger(item)&&item>=low&&item<=high;
 if(Object.keys(value).some(key=>!directiveKeys.includes(key))||value.version!==1||typeof value.originId!=="string"||typeof value.by!=="string"||!/^[A-Za-z0-9._-]{1,64}$/u.test(value.by)||!count(value.sequence,1,Number.MAX_SAFE_INTEGER)||!count(value.wallMs,0,Number.MAX_SAFE_INTEGER)||typeof value.reason!=="string"||value.reason.length>500||(value.drainMs!==undefined&&!count(value.drainMs,1000,300_000))||(value.mode!==undefined&&value.mode!=="restart"&&value.mode!=="rebaseline"&&value.mode!=="adopt-store"))return {kind:"refused",why:"shape"};
 if(value.originId!==originId)return {kind:"refused",why:"origin"};
 return value.sequence<=handled?{kind:"idle"}:{kind:"due",directive:value};
}

/** 🗣️ The bilingual words of one outcome of an order. */
export function directedMessageV1(state,sequence,by,why){
 if(state==="refused"&&typeof why==="string"&&why.startsWith("dry-import: "))return {en:`The boot stage refuses the order of ${by}: the worktree code does not import (${why.slice(12)}), the running daemon stays`,de:`Die Boot-Stufe verweigert den Auftrag von ${by}: der Code des Arbeitsverzeichnisses lässt sich nicht importieren (${why.slice(12)}), der laufende Daemon bleibt`};
 if(state==="refused")return {en:`The boot stage ignores the order of ${by}: ${why==="origin"?"it names another origin":"it is not a closed order"}`,de:`Die Boot-Stufe ignoriert den Auftrag von ${by}: ${why==="origin"?"er nennt einen anderen Ursprung":"er ist kein geschlossener Auftrag"}`};
 if(state==="restarted")return {en:`The boot stage restarted after the directed restart ${sequence} of ${by}`,de:`Die Boot-Stufe wurde nach dem angewiesenen Neustart ${sequence} von ${by} neu gestartet`};
 return {en:`The boot stage stopped the daemon on the directed restart ${sequence} of ${by} and exits for its respawn (not a watchdog kill)`,de:`Die Boot-Stufe hat den Daemon auf den angewiesenen Neustart ${sequence} von ${by} beendet und beendet sich für den Neustart (kein Wächter-Abschuss)`};
}

const originOf=root=>{const machine=readJson(join(root,".cache","f","machine.json"));return typeof machine?.originId==="string"&&typeof machine.storeRoot==="string"?{originId:machine.originId,store:machine.storeRoot}:undefined;};
const handledSequence=root=>{const value=readJson(handledFile(root));return Number.isInteger(value?.sequence)&&value.sequence>=0?value.sequence:0;};

/** 💀️ The policy of the dead recovery (`DeadRecovery` of the entry schema). */
export const deadRecoveryPolicyV1=Object.freeze({graceMilliseconds:60_000,legacyDeadlineMilliseconds:900_000,sealedRunFile:"sealed-run.json",recordFile:"newer-code.json"});

/** 💀️ Whether an upgrade record is a dead recovery (`DeadRecoveryCase` of the entry schema; twin of `dead_recovery_verdict` of `./🦀️.rs`, played by the same vectors): `abandon` for a `recovering` record while no daemon runs whose deadline plus the grace passed (`atMs` plus the legacy deadline without one) or when a native engine is about to start while a `sealed-run.json` waits, else `keep`.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `deadRecovery` */
export function deadRecoveryVerdictV1(record,nowMs,nativeSealedRun,policy=deadRecoveryPolicyV1){
 if(typeof record!=="object"||record===null||record.state!=="recovering"||!Number.isFinite(record.atMs))return "keep";
 const deadline=Number.isFinite(record.deadlineMs)?record.deadlineMs:record.atMs+policy.legacyDeadlineMilliseconds;
 return nativeSealedRun||nowMs>=deadline+policy.graceMilliseconds?"abandon":"keep";
}

/** 💀️ Ends a recovery that no daemon can finish: reads the upgrade record of the worktree, and on `abandon` rewrites it (and its copy below `<store>/v1/origins/<origin>/`) as `exhausted` with the attempts and step it had, then removes the `sealed-run.json` request when `native` says a native engine starts (only the script supervisor consumes it). Returns the verdict; never throws.
 * @see ./🧬️schema/🔣️.json `DeadRecovery` */
export function settleDeadRecoveryV1(root,store,native,nowMs=Date.now()){
 try{
  const policy=deadRecoveryPolicyV1,local=join(root,".cache","f",policy.recordFile),request=join(root,".cache","f","boot",policy.sealedRunFile),record=readJson(local);
  const verdict=deadRecoveryVerdictV1(record,nowMs,native&&existsSync(request));
  if(verdict!=="abandon")return verdict;
  const ended=JSON.stringify({...record,state:"exhausted",atMs:nowMs,nextMs:null,deadlineMs:null});
  writeAtomic(local,ended);
  if(typeof store==="string"&&typeof record.originId==="string"){const remote=join(store,"v1","origins",record.originId,policy.recordFile);if(existsSync(dirname(remote)))try{writeAtomic(remote,ended);}catch{}}
  if(native)rmSync(request,{force:true});
  return verdict;
 }catch{return "keep";}
}

/** 📣️ Records one outcome of an order locally (`.cache/f/boot/directed-restart.json`) and publishes it as `supervisor-outcome.json` into the origin folder of the store, bounded by `storeMs`; never throws. */
async function publishDirected(root,outcome,storeMs){
 const body=JSON.stringify(outcome);
 try{writeAtomic(directedFile(root),body);}catch{}
 const where=originOf(root);
 if(where===undefined)return;
 try{
  const directory=join(where.store,"v1","origins",where.originId),temporary=join(directory,`.supervisor-outcome.${process.pid}.${randomBytes(4).toString("hex")}.tmp`);
  await timed((async()=>{try{await fs.writeFile(temporary,body);await fs.rename(temporary,join(directory,"supervisor-outcome.json"));}catch(error){await fs.rm(temporary,{force:true}).catch(()=>{});throw error;}})(),storeMs);
 }catch{}
}

/** 🧾️ How many of the last output lines of the failed child a boot fault keeps. */
export const bootFaultTailLinesV1=20;

/** 🧹️ Removes the boot fault of the origin once a start reached its ready state, so a record of an old loop never outlives the loop (never throws; absent is fine). */
export async function clearBootFaultV1(root,limits){
 const where=originOf(root);if(where===undefined)return;
 try{await timed(fs.rm(join(where.store,"v1","origins",where.originId,"boot-fault.json"),{force:true}),limits.storeMs);}catch{}
}

/** 🚨️ The boot fault of an origin (`<store>/v1/origins/<origin>/boot-fault.json`): written when the last `limits.faultCount` attempts of this boot ended with the same kill or failure (digits of durations ignored), so a machine that loops on the same end is visible in the store with origin, count, reason, the last output lines of the child (`tail`) and time. Returns the record or `null`. */
export async function recordBootFaultV1(root,attempts,limits){
 const outcomes=attempts.map(row=>String(row.outcome).replace(/\d+/gu,"N")),last=outcomes.at(-1);
 if(last===undefined||!/^exit (?!0\b)/u.test(String(attempts.at(-1).outcome)))return null;
 let count=0;for(let index=outcomes.length-1;index>=0&&outcomes[index]===last;index--)count++;
 if(count<limits.faultCount)return null;
 const where=originOf(root);if(where===undefined)return null;
 const record={version:1,originId:where.originId,count,reason:String(attempts.at(-1).outcome).slice(0,200),source:attempts.at(-1).source??null,tail:(Array.isArray(attempts.at(-1).tail)?attempts.at(-1).tail:[]).slice(-bootFaultTailLinesV1).map(line=>String(line).slice(0,300)),wallMs:Date.now()};
 const directory=join(where.store,"v1","origins",where.originId),temporary=join(directory,`.boot-fault.${process.pid}.${randomBytes(4).toString("hex")}.tmp`);
 try{await timed((async()=>{try{await fs.writeFile(temporary,JSON.stringify(record));await fs.rename(temporary,join(directory,"boot-fault.json"));}catch(error){await fs.rm(temporary,{force:true}).catch(()=>{});throw error;}})(),limits.storeMs);}catch{return null;}
 return record;
}

async function readDirective(root,storeMs){
 const where=originOf(root);
 if(where===undefined)return undefined;
 let raw;
 try{raw=await timed(fs.readFile(join(where.store,"v1","origins",where.originId,"supervisor-restart.json"),"utf8"),storeMs);}catch{return undefined;}
 let value=null;
 try{value=JSON.parse(raw);}catch{}
 const verdict=directiveVerdictV1(value,where.originId,handledSequence(root)),found=typeof value==="object"&&value!==null?value:{};
 return {verdict,digest:sha(raw),by:typeof found.by==="string"&&/^[A-Za-z0-9._-]{1,64}$/u.test(found.by)?found.by:"unknown",sequence:Number.isInteger(found.sequence)?found.sequence:0};
}

async function confirmDirected(root,storeMs){
 const earlier=readJson(directedFile(root));
 if(earlier?.state!=="stopping"||earlier.pid===process.pid)return;
 await publishDirected(root,{...earlier,state:"restarted",pid:process.pid,atMs:Date.now(),message:directedMessageV1("restarted",earlier.sequence,earlier.by)},storeMs);
}

/** 🔄️ Whether the installed boot program is newer than the one this process runs: the manifest names a higher `bootVersion` and a `boot.mjs` of another hash, and the installed files are intact. Only the installed `boot.mjs` itself refreshes (never `boot.prev.mjs`, the fallback), so a failing new program cannot make the old one restart in a loop. */
export function bootRefreshDueV1(entry,running=ownSha,runningVersion=bootVersionV1,runningFile=fileURLToPath(import.meta.url)){
 if(running===undefined||basename(runningFile)!=="boot.mjs")return false;
 const manifest=readJson(join(entry,"entry.json")),installed=manifest?.files?.["boot.mjs"]?.sha256;
 return typeof installed==="string"&&installed!==running&&Number.isInteger(manifest.bootVersion)&&manifest.bootVersion>runningVersion&&verifyV1(entry).length===0;
}
/** 📡️ The policy of the boot channel (`BootChannel` of the entry schema): the boot program updates itself from the snapshot that the store pins, only to a higher boot version, with bounded attempts and a doubling backoff, and never reads or writes `retired.json`.
 * @see ./🧬️schema/🔣️.json */
export const bootChannelPolicyV1=Object.freeze({maximumAttempts:5,backoffMilliseconds:60000,backoffMaximumMilliseconds:3600000,intervalMilliseconds:300000,scanLimit:16,installTimeoutMilliseconds:300000,stateFile:"boot-channel.json",bootFiles:Object.freeze(["🟨️.mjs","🐚️.sh","🔵️.ps1"]),closureFile:"🧩️gate-closure/🟨️.mjs",closureSource:"../🧷️sidecars/🕸️mesh/🧩️gate-closure/🟨️.mjs",readerFile:"💽️statfs/🟨️.mjs",readerSource:"../../../../../../🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs",messages:Object.freeze({
 "channel.pin-missing":Object.freeze({en:"The store holds no complete snapshot, the boot program stays",de:"Der Speicher enthält keinen vollständigen Snapshot, das Boot-Programm bleibt"}),
 "channel.incomplete":Object.freeze({en:"The pinned snapshot is incomplete or does not match its seal, the boot program stays",de:"Der festgelegte Snapshot ist unvollständig oder passt nicht zu seinem Siegel, das Boot-Programm bleibt"}),
 "channel.no-boot":Object.freeze({en:"The pinned snapshot carries no boot program, the boot program stays",de:"Der festgelegte Snapshot enthält kein Boot-Programm, das Boot-Programm bleibt"}),
 "channel.not-newer":Object.freeze({en:"The pinned snapshot carries no newer boot program, nothing to do",de:"Der festgelegte Snapshot enthält kein neueres Boot-Programm, nichts zu tun"}),
 "channel.backoff":Object.freeze({en:"The last update attempt failed, the next one waits for its backoff",de:"Der letzte Aktualisierungsversuch scheiterte, der nächste wartet auf seine Wartezeit"}),
 "channel.exhausted":Object.freeze({en:"The update to the pinned boot program failed too often, no further attempt for this snapshot",de:"Die Aktualisierung auf das festgelegte Boot-Programm scheiterte zu oft, kein weiterer Versuch für diesen Snapshot"}),
 "channel.install":Object.freeze({en:"The boot program is updated from the pinned snapshot",de:"Das Boot-Programm wird aus dem festgelegten Snapshot aktualisiert"}),
 "channel.installed":Object.freeze({en:"The boot program was updated, the previous one stays as fallback",de:"Das Boot-Programm wurde aktualisiert, das vorherige bleibt als Rückfall"}),
 "channel.refused":Object.freeze({en:"The new boot program was refused, the installed one stays",de:"Das neue Boot-Programm wurde abgelehnt, das installierte bleibt"})})});

/** 🌳️ The most sealed files of the boot program, its gate and its statfs reader that the channel checks before it runs the installer of a snapshot in place. */
const channelTreeRowsV1=256;

/** ⏳️ The wait before attempt number `attempts + 1`: `backoffMs` doubling per failed attempt, at most `maximumMs`. */
export const bootChannelBackoffV1=(attempts,backoffMs=bootChannelPolicyV1.backoffMilliseconds,maximumMs=bootChannelPolicyV1.backoffMaximumMilliseconds)=>Math.min(backoffMs*2**Math.max(0,attempts-1),maximumMs);

/** ⚖️ The verdict of the boot channel (`BootChannelCase`; twin of `channel_verdict` in `🦀️.rs`, played by the same vectors): nothing is done without a pin, with an incomplete or boot-less snapshot or when the snapshot is not strictly newer than the installed boot version; for a newer one the attempts of the same digest are bounded and spaced by their backoff.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `channel` */
export function bootChannelVerdictV1({pinned,complete,snapshotBoot,installedBoot,stateDigest,attempts,nextMs,nowMs},policy=bootChannelPolicyV1){
 if(pinned===null||pinned===undefined)return {action:"idle",reason:"channel.pin-missing"};
 if(!complete)return {action:"idle",reason:"channel.incomplete"};
 if(!Number.isInteger(snapshotBoot))return {action:"idle",reason:"channel.no-boot"};
 if(snapshotBoot<=installedBoot)return {action:"idle",reason:"channel.not-newer"};
 if(stateDigest===pinned){
  if(attempts>=policy.maximumAttempts)return {action:"stop",reason:"channel.exhausted"};
  if(nowMs<nextMs)return {action:"wait",reason:"channel.backoff"};
 }
 return {action:"install",reason:"channel.install"};
}

/** 📌️ The snapshot the boot channel follows, by the rule of the healer (`healPinnedV1`) and the publisher: the first pin of `event-pins.json` that is a complete daemon snapshot, else the newest complete snapshot of the store (`createdMs`, then the lower digest); a pin without a closed seal is skipped, never waited for (twin of `channel_pick` in `🦀️.rs`).
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `channelPick` */
export function bootChannelPickV1(pins,snapshots){
 const complete=new Map(snapshots.filter(row=>row.complete).map(row=>[row.digest,row]));
 for(const digest of pins)if(complete.has(digest))return digest;
 let best;
 for(const row of complete.values())if(best===undefined||row.createdMs>best.createdMs||row.createdMs===best.createdMs&&row.digest<best.digest)best=row;
 return best?.digest??null;
}

const channelNotice=(code,extra="")=>{const row=bootChannelPolicyV1.messages[code];return `${row.en}${extra} / ${row.de}${extra}`;};

/** 📡️ One step of the boot channel: reads the highest pin of `<store>/v1/bootstrap/event-pins.json`, checks that the sealed snapshot names its own directory, that every sealed file of its entry, gate and statfs-reader directories matches the sha256 and byte count of the seal and which `bootVersionV1` the program carries, and runs the installer of the snapshot in place (`install` of the sealed `🟨️.mjs`, so that a newer program finds the whole sealed tree around it and the channel needs no list of the files it imports), which runs its own self-test, keeps the previous program as `boot.prev.mjs` and never installs a lower or equal version). Failures are counted per digest with a doubling backoff and stop after `maximumAttempts`. It touches nothing of any origin: no `retired.json`, no publishing state. Resolves to the action word (`idle`, `wait`, `stop`, `installed`, `current`, `refused`, `cancelled`).
 * @see ./🧬️schema/🔣️.json BootChannel */
export async function bootChannelV1({entry,store,worktree,moduleRel,environment=process.env,limits=limitsV1(environment),say=()=>{},signal=new AbortController().signal,now=Date.now(),spawned=()=>{}}){
 if(store===undefined||store===null||signal.aborted)return "idle";
 const policy=bootChannelPolicyV1,stateFile=join(entry,policy.stateFile),manifest=readJson(join(entry,"entry.json")),installedBoot=Math.max(bootVersionV1,Number.isInteger(manifest?.bootVersion)?manifest.bootVersion:0);
 const code=join(store,"v1","bootstrap","code");
 let pinned=null,complete=false,snapshotBoot=null,program=null,installer=null;
 try{
  const describe=async digest=>{
   try{
    const seal=JSON.parse(await timed(fs.readFile(join(code,digest,"sealed.json"),"utf8"),limits.storeMs));
    return {digest,createdMs:Number(seal.createdMs)||0,complete:seal.digest===digest&&Array.isArray(seal.files)&&typeof seal.moduleRoot==="string"&&seal.files.some(file=>file.path===`${seal.moduleRoot}/🔁️replica/📜️script.ts`),seal};
   }catch{return {digest,createdMs:0,complete:false};}
  };
  const pins=Object.values((await readJsonBoundedV1(join(store,"v1","bootstrap","event-pins.json"),limits.storeMs))?.pins??{}).filter(digest=>/^[0-9a-f]{64}$/u.test(String(digest))),rows=new Map();
  for(const [index,row] of (await Promise.all(pins.map(describe))).entries())rows.set(pins[index],row);
  if(!pins.some(digest=>rows.get(digest).complete)){
   const names=(await timed(fs.readdir(code,{withFileTypes:true}),limits.storeMs)).filter(item=>item.isDirectory()&&/^[0-9a-f]{64}$/u.test(item.name)).map(item=>item.name),stamped=await Promise.all(names.map(async name=>{try{return {name,at:(await timed(fs.stat(join(code,name)),limits.storeMs)).mtimeMs};}catch{return {name,at:0};}})),ordered=stamped.sort((left,right)=>right.at-left.at).slice(0,policy.scanLimit);
   const fresh=ordered.filter(item=>!rows.has(item.name));
   for(const [index,row] of (await Promise.all(fresh.map(item=>describe(item.name)))).entries())rows.set(fresh[index].name,row);
  }
  pinned=bootChannelPickV1(pins,[...rows.values()]);
  const picked=pinned===null?undefined:rows.get(pinned);
  if(picked!==undefined){
   const seal=picked.seal,base=`${seal.moduleRoot}/🔁️replica/🥾️entry/`,meshBase=`${seal.moduleRoot}/🔁️replica/🧷️sidecars/🕸️mesh/`,readerPath=posix.normalize(`${base}${policy.readerSource}`),readerBase=`${posix.dirname(readerPath)}/`,files=policy.bootFiles.map(name=>seal.files.find(file=>file.path===`${base}${name}`));
   const tree=seal.files.filter(file=>file.path.startsWith(base)||file.path.startsWith(meshBase)||file.path.startsWith(readerBase));
   if(files.every(row=>row!==undefined&&!row.path.split("/").some(part=>part===".."||part===""))){
    if(!tree.some(file=>file.path===readerPath))throw Error("the snapshot lacks the statfs reader");
    if(!tree.some(file=>file.path===posix.normalize(`${base}${policy.closureSource}`)))throw Error("the snapshot lacks the gate closure module");
    if(tree.length>channelTreeRowsV1)throw Error("the sealed tree of the boot program is too large");
    for(const row of tree){
     if(row.path.split("/").some(part=>part===".."||part===""))throw Error(`unsound ${row.path}`);
     const data=await timed(fs.readFile(join(code,pinned,"files",...row.path.split("/"))),limits.storeMs);
     if(data.length!==row.bytes||sha(data)!==row.sha256)throw Error(`changed ${row.path}`);
     if(row.path===`${base}${policy.bootFiles[0]}`){program=data;installer=join(code,pinned,"files",...row.path.split("/"));}
    }
    complete=true;
    const match=/export const bootVersionV1=(\d+);/u.exec(program.toString("utf8"));
    snapshotBoot=match===null?null:Number(match[1]);
   }
  }
 }catch{complete=false;}
 const previous=readJson(stateFile),verdict=bootChannelVerdictV1({pinned,complete,snapshotBoot,installedBoot,stateDigest:previous?.digest??null,attempts:previous?.attempts??0,nextMs:previous?.nextMs??0,nowMs:now},policy);
 if(verdict.action!=="install"){
  if(verdict.action==="wait"||verdict.action==="stop")say(channelNotice(verdict.reason));
  return verdict.action;
 }
 const attempts=previous?.digest===pinned?previous.attempts:0,fail=reason=>{
  const count=attempts+1;
  try{writeAtomic(stateFile,JSON.stringify({version:1,digest:pinned,attempts:count,nextMs:now+bootChannelBackoffV1(count,limits.channelBackoffMs,limits.channelBackoffMaxMs),atMs:now,reason:String(reason).slice(0,512)}));}catch{}
  say(channelNotice("channel.refused",` (${String(reason).slice(0,200)}; ${count}/${policy.maximumAttempts})`));
  return "refused";
 };
 say(channelNotice("channel.install",` (${pinned.slice(0,8)}, boot ${snapshotBoot})`));
 try{
  const run=await new Promise(done=>{
   const child=spawn(process.execPath,[installer,"install","--worktree",worktree,"--module",moduleRel,"--store",store],{env:{...environment,SEMIO_FLEET_ENTRY_DIR:entry},stdio:["ignore","pipe","pipe"],windowsHide:true});
   let out="",err="",over=false;
   const stop=()=>{try{child.kill("SIGKILL");}catch{}},timer=setTimeout(()=>{over=true;stop();},limits.channelInstallMs),abort=()=>{over=true;stop();};
   signal.addEventListener("abort",abort,{once:true});
   spawned();
   child.stdout.on("data",chunk=>{out+=chunk;});child.stderr.on("data",chunk=>{err+=chunk;});
   child.on("error",error=>{clearTimeout(timer);done({error:error.message});});
   child.on("close",()=>{clearTimeout(timer);signal.removeEventListener("abort",abort);const line=out.trim().split("\n").filter(row=>row.startsWith("{")).pop();let result;try{result=line===undefined?undefined:JSON.parse(line);}catch{}done(over?{error:signal.aborted?"cancelled":"the install timed out"}:{result,error:result===undefined?(err||"no result").slice(0,300):undefined});});
  });
  if(signal.aborted)return "cancelled";
  if(run.error!==undefined)return fail(run.error);
  if(run.result.action==="installed"||run.result.action==="current"){
   rmSync(stateFile,{force:true});
   say(channelNotice("channel.installed",` (boot ${snapshotBoot})`));
   return run.result.action;
  }
  return fail(`${run.result.action}: ${run.result.reason??""}`);
 }catch(error){return fail(text(error));}
}

const restartFile=root=>join(root,".cache","f","boot","loop-blocked-restart.json");
const installedNames=Object.freeze({".mjs":"boot.mjs",".sh":"boot.sh",".ps1":"boot.ps1"});

/** 📂️ The per-account directory of the installed boot program, outside every worktree and writable without privileges: `~/Library/Application Support/semio/fleet/entry` on macOS (not a folder that asks for consent, unlike Documents), `$XDG_DATA_HOME/semio/fleet/entry` (default `~/.local/share`) on Linux and `%LOCALAPPDATA%\semio\fleet\entry` on Windows. `SEMIO_FLEET_ENTRY_DIR` overrides it (tests). */
export function entryDirectoryV1(env=process.env,platform=process.platform,home=homedir()){
 const {join:combine}=platform==="win32"?win32:posix;
 return env.SEMIO_FLEET_ENTRY_DIR??(platform==="win32"?combine(env.LOCALAPPDATA??combine(home,"AppData","Local"),"semio","fleet","entry"):platform==="darwin"?combine(home,"Library","Application Support","semio","fleet","entry"):combine(env.XDG_DATA_HOME??combine(home,".local","share"),"semio","fleet","entry"));
}

/** ⏱️ The limits in milliseconds, each overridable by `SEMIO_FLEET_ENTRY_<NAME>`: a start is early while it has not reached its ready state or ran for less than `EARLY_MS`; a daemon not ready after `READY_MS` (which also bounds the boot and open phases), silent for `SILENT_MS` or, once it runs, blocked for `KILL_MS` is killed (a native daemon only when, besides, neither its turn count nor its step or progress in the beat changed for `NATIVE_KILL_MS`, longer than its own 20-minute stall watchdog, so a long first turn that goes on is not killed; `FAULT_COUNT` identical failed ends in a row write `boot-fault.json` of the origin to the store); a stopping daemon gets `GRACE_MS`; the watch polls every `POLL_MS`; with nothing runnable the program waits `BACKOFF_MS`, doubling up to `BACKOFF_MAX_MS`; the store answers within `STORE_MS`; a refused snapshot is skipped for `REFUSE_MS`. */
export function limitsV1(env=process.env){
 const number=(name,fallback)=>{const raw=env[`SEMIO_FLEET_ENTRY_${name}`],value=raw===undefined||raw===""?NaN:Number(raw);return Number.isFinite(value)&&value>=0?value:fallback;};
 return {earlyMs:number("EARLY_MS",60_000),readyMs:number("READY_MS",900_000),silentMs:number("SILENT_MS",30_000),killMs:number("KILL_MS",120_000),nativeKillMs:number("NATIVE_KILL_MS",1_500_000),gateWatchMs:number("GATE_WATCH_MS",30_000),stallMs:number("STALL_MS",300_000),takeoverDwellMs:nativePublicationV1.takeoverDwellMilliseconds,takeoverQuietMs:nativePublicationV1.takeoverQuietMilliseconds,rebaselineHoldMaxMs:number("REBASELINE_HOLD_MS",nativePublicationV1.rebaselineHoldMaximumMilliseconds),promotionDwellMs:number("PROMOTION_DWELL_MS",nativePublicationV1.promotionDwellMilliseconds),takeoverMs:number("TAKEOVER_MS",120_000),faultCount:number("FAULT_COUNT",3),graceMs:number("GRACE_MS",20_000),pollMs:number("POLL_MS",1000),backoffMs:number("BACKOFF_MS",5000),backoffMaxMs:number("BACKOFF_MAX_MS",300_000),storeMs:number("STORE_MS",20_000),refuseMs:number("REFUSE_MS",3_600_000),gateMs:number("GATE_MS",180_000),gateRetryMs:number("GATE_RETRY_MS",600_000),stepMs:number("STEP_MS",120_000),lastGoodMs:number("LAST_GOOD_MS",300_000),dryImportMs:number("DRY_IMPORT_MS",30_000),channelIntervalMs:number("CHANNEL_INTERVAL_MS",bootChannelPolicyV1.intervalMilliseconds),channelBackoffMs:number("CHANNEL_BACKOFF_MS",bootChannelPolicyV1.backoffMilliseconds),channelBackoffMaxMs:number("CHANNEL_BACKOFF_MAX_MS",bootChannelPolicyV1.backoffMaximumMilliseconds),channelInstallMs:number("CHANNEL_INSTALL_MS",bootChannelPolicyV1.installTimeoutMilliseconds)};
}

function intact(directory){
 try{
  const seal=JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8"));
  if(!Array.isArray(seal.files)||seal.files.length===0)return undefined;
  for(const file of seal.files)if(sha(readFileSync(join(directory,"files",...file.path.split("/"))))!==file.sha256)return undefined;
  return seal;
 }catch{return undefined;}
}

const refusedOf=(entry,now)=>{const value=readJson(join(entry,"refused.json"));return new Set(Object.entries(value?.digests??{}).filter(([,until])=>typeof until==="number"&&until>now).map(([digest])=>digest));};
function refuse(entry,digest,now,limits){
 const value=readJson(join(entry,"refused.json")),digests=Object.fromEntries(Object.entries(value?.digests??{}).filter(([,until])=>typeof until==="number"&&until>now));
 digests[digest]=now+limits.refuseMs;
 try{writeAtomic(join(entry,"refused.json"),JSON.stringify({version:1,digests}));}catch{}
}

function supervisorOf(base,moduleRel){
 const path=join(base,...moduleRel.split("/"),"🔁️replica","🛟️supervisor","🟦️.ts");
 return existsSync(path)?path:undefined;
}

const readCompanionsV1=(source,program)=>gateClosureRowsV1(source,program);
const companionsHeldV1=(directory,rows)=>rows.every(row=>{try{return readFileSync(join(directory,...row.path.split("/")),"utf8")===row.text;}catch{return false;}});
const putCompanionsV1=installGateClosureV1;

/** 🔒️ Keeps the sealed source of the gate beside the boot program (`<entry>/gate/🟨️.mjs`, `<entry>/gate/🧬️schema/🔣️.json`) and the hash of the pair that answered its check (`verified.json`), so that the boot program can put the gate back without the worktree when an older provisioner overwrote it; never throws, never replaces a sealed gate of a higher gate version. */
function sealGateV1(entry,source,verified){
 if(typeof entry!=="string")return;
 try{
  const version=text=>{const match=/export const meshGateVersionV1=(\d+);/u.exec(text);return match===null?0:Number(match[1]);};
  const program=readFileSync(join(source,"🟨️.mjs"),"utf8"),schema=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8"),target=join(entry,"gate");
  let held;try{held=readFileSync(join(target,"🟨️.mjs"),"utf8");}catch{}
  if(held!==undefined&&version(held)>version(program))return;
  const companions=readCompanionsV1(source,program);
  mkdirSync(join(target,"🧬️schema"),{recursive:true});putCompanionsV1(target,companions);
  writeAtomic(join(target,"🟨️.mjs"),program);writeAtomic(join(target,"🧬️schema","🔣️.json"),schema);writeAtomic(join(target,"verified.json"),JSON.stringify({version:1,sha256:verified}));
 }catch{}
}

/** 💽️ Puts the statfs reader of this boot program next to the installed gate (`<directory>/💽️statfs/🟨️.mjs`), where `mesh.mjs` imports it; written by a rename and only when it differs. Never throws. */
let readerOverrideV1;
const readerFileV1=()=>readerOverrideV1??statfsReaderFileV1;

/** 🌳️ The sealed code snapshot of the store whose boot program is exactly `program` (the pins first, then the newest snapshots, as the channel looks): the entry directory inside it, after every sealed file of its gate and statfs-reader directories matched the seal, or `undefined`. A boot program that an older channel staged alone finds its reader and its gate source here. */
function sealedTreeV1(store,program){
 try{
  const code=join(store,"v1","bootstrap","code"),policy=bootChannelPolicyV1,pins=Object.values(readJson(join(store,"v1","bootstrap","event-pins.json"))?.pins??{}).map(String);
  const newest=readdirSync(code).filter(name=>/^[0-9a-f]{64}$/u.test(name)).map(name=>({name,at:statSync(join(code,name)).mtimeMs})).sort((left,right)=>right.at-left.at).slice(0,policy.scanLimit).map(item=>item.name);
  for(const digest of new Set([...pins,...newest])){
   const seal=readJson(join(code,digest,"sealed.json"));
   if(seal?.digest!==digest||!Array.isArray(seal.files)||typeof seal.moduleRoot!=="string")continue;
   const base=`${seal.moduleRoot}/🔁️replica/🥾️entry/`,row=seal.files.find(file=>file.path===`${base}${policy.bootFiles[0]}`);
   if(row===undefined||row.sha256!==sha(program))continue;
   const readerPath=posix.normalize(`${base}${policy.readerSource}`),tree=seal.files.filter(file=>file.path.startsWith(`${seal.moduleRoot}/🔁️replica/🧷️sidecars/🕸️mesh/`)||file.path.startsWith(`${posix.dirname(readerPath)}/`));
   if(!tree.some(file=>file.path===readerPath)||!tree.some(file=>file.path===posix.normalize(`${base}${policy.closureSource}`))||tree.length>channelTreeRowsV1)continue;
   if(tree.every(file=>{try{return !file.path.split("/").some(part=>part===".."||part==="")&&sha(readFileSync(join(code,digest,"files",...file.path.split("/"))))===file.sha256;}catch{return false;}}))return join(code,digest,"files",...base.split("/"));
  }
 }catch{}
 return undefined;
}

function putReaderV1(directory){
 try{
  const target=join(directory,...bootChannelPolicyV1.readerFile.split("/")),data=readFileSync(readerFileV1());
  try{if(readFileSync(target).equals(data))return;}catch{}
  writeAtomic(target,data);
 }catch{}
}

/** 🚪️ Enrols this machine into the mesh by itself: runs `mesh.mjs enrol --worktree <worktree>` of the installed gate in `directory` (keys, signed roster entry, trust files, service; every step idempotent), bounded by `timeoutMs`. `run` is the injectable spawn (default `spawnSync`); returns `{ok,status}` and never throws, so a machine without a gate or runtime only reports it.
 * @see ../🧷️sidecars/🕸️mesh/🟨️.mjs */
export function enrolMeshV1({directory,worktree,runtime=process.execPath,timeoutMs=120_000,run=spawnSync}){
 try{
  if(!existsSync(join(directory,"mesh.mjs")))return {ok:false,status:null};
  const result=run(runtime,[join(directory,"mesh.mjs"),"enrol","--worktree",worktree],{timeout:timeoutMs,stdio:"ignore",windowsHide:true});
  return {ok:result.status===0,status:result.status??null};
 }catch{return {ok:false,status:null};}
}

/** 📍️ The directory of the installed gate of this machine, named by the sealed mesh schema of `entry`, or `undefined` without a usable sealed schema. */
const gateDirectoryV1=(entry,environment,platform)=>{
 const label={darwin:"macos",win32:"windows"}[platform]??"linux",relative=readJson(join(entry,"gate","🧬️schema","🔣️.json"))?.definitions?.Policy?.const?.directory?.[label];
 return typeof relative==="string"?environment.SEMIO_FLEET_MESH_DIR??join(environment.HOME??environment.USERPROFILE??homedir(),...relative.split(/[\\/]/u)):undefined;
};

/** 🔎️ Which files of the import closure of the sealed gate are missing from the installed gate directory, by existence alone (cheap enough for every pass of the daemon): `{missing:[...]}`, or `{missing:null}` when the closure cannot be read from the sealed gate (it predates the closure) or no gate directory is known. */
export function gateClosureMissingV1({entry,environment=process.env,platform=process.platform}){
 const source=join(entry,"gate"),directory=gateDirectoryV1(entry,environment,platform);
 if(directory===undefined)return {missing:null};
 try{
  const paths=gateClosureV1(readFileSync(join(source,"🟨️.mjs"),"utf8"),path=>readFileSync(join(source,...path.split("/")),"utf8"));
  return {missing:paths.filter(path=>!existsSync(join(directory,...path.split("/"))))};
 }catch{return {missing:null};}
}

/** 🩹️ Heals a dead gate with no operator: puts the gate and its whole closure back from the sealed gate, and when the sealed gate cannot (it predates the closure) or the closure is still incomplete, refreshes the gate from the source of the worktree `from` (the entry directory of its module), which checks the new gate before it replaces the old. `absent` when no gate is installed at all.
 * @see restoreGateV1 refreshGateV1 */
export function healGateV1({entry,from,environment=process.env,platform=process.platform}){
 const restored=restoreGateV1({entry,environment,platform});
 if(restored.action==="absent")return restored;
 const {missing}=gateClosureMissingV1({entry,environment,platform});
 if(restored.action!=="no-source"&&restored.action!=="refused"&&missing!==null&&missing.length===0)return restored;
 return refreshGateV1({from,environment,platform,entry});
}

/** 🛟️ Puts the gate back from the sealed source of the boot program when the installed copy differs (an older provisioner of a daemon that runs old worktree code wrote its own over it): `current`, `newer-kept` (the installed gate has a higher gate version), `absent`, `no-source`, `restored` (the pair is the one that answered its check once, written without a new check) or the result of a full `refreshGateV1` when the sealed pair was never verified. Never throws. */
export function restoreGateV1({entry,environment=process.env,platform=process.platform}){
 const source=join(entry,"gate");
 let program,schema;
 let companions;
 try{program=readFileSync(join(source,"🟨️.mjs"),"utf8");schema=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8");companions=readCompanionsV1(source,program);}catch{return {action:"no-source"};}
 const verified=readJson(join(source,"verified.json"))?.sha256;
 let parsed;try{parsed=JSON.parse(schema);}catch{return {action:"no-source"};}
 const label={darwin:"macos",win32:"windows"}[platform]??"linux",relative=parsed.definitions?.Policy?.const?.directory?.[label];
 if(typeof relative!=="string"||!meshVerbsClosedV1(parsed.definitions.Policy.const))return {action:"refused",reason:"the sealed mesh schema is not usable"};
 const directory=environment.SEMIO_FLEET_MESH_DIR??join(environment.HOME??environment.USERPROFILE??homedir(),...relative.split(/[\\/]/u)),installed=join(directory,"mesh.mjs"),installedSchema=join(directory,"mesh-schema.json");
 if(!existsSync(installed))return {action:"absent"};
 const version=text=>{const match=/export const meshGateVersionV1=(\d+);/u.exec(text);return match===null?0:Number(match[1]);};
 const body=program.replace('"./🧬️schema/🔣️.json"','"./mesh-schema.json"'),schemaBody=`${JSON.stringify(parsed,null,1)}\n`;
 let held,heldSchema;try{held=readFileSync(installed,"utf8");heldSchema=readFileSync(installedSchema,"utf8");}catch{}
 if(held===body&&heldSchema===schemaBody&&companionsHeldV1(directory,companions)){putReaderV1(directory);return {action:"current"};}
 if(held!==undefined&&version(held)>version(program))return {action:"newer-kept"};
 if(verified===sha(Buffer.from(`${body}\0${schemaBody}`))){try{putReaderV1(directory);putCompanionsV1(directory,companions);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);return {action:"restored"};}catch(error){return {action:"refused",reason:text(error)};}}
 return refreshGateV1({from:entry,environment,platform,entry,source});
}

/** 🐚️ Whether a mesh policy has a verb set without a `shell` verb: the gate refuses `shell` as an unknown verb and no policy value can turn it on.
 * @see ../🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json `Policy.verbs` */
const meshVerbsClosedV1=policy=>typeof policy?.verbs==="object"&&policy.verbs!==null&&!Object.hasOwn(policy.verbs,"shell");

/** 🧹️ Removes the `.refresh-<12 hex>` candidates of `directory` older than `olderThanMs` (a check that was killed never ran its cleanup); answers the number removed. */
export function sweepRefreshCandidatesV1(directory,olderThanMs,nowMs=Date.now()){
 let names;try{names=readdirSync(directory);}catch{return 0;}
 let removed=0;for(const name of names){if(!/^\.refresh-[0-9a-f]{12}$/u.test(name))continue;const path=join(directory,name);try{if(nowMs-statSync(path).mtimeMs<olderThanMs)continue;rmSync(path,{recursive:true,force:true});removed++;}catch{}}
 return removed;
}

/** 🚪️ Refreshes the installed copy of the fleet gate of this machine from the mesh module of the source this boot program is installed from (`<from>/../🧷️sidecars/🕸️mesh`): the gate is `mesh.mjs` with its schema `mesh-schema.json` in the mesh directory, and only a running daemon's `provision` ever rewrote them, so a silent machine kept its old gate for ever. The candidate is written to a private directory, must answer a local `status` and must refuse `shell` as an unknown verb (the mesh schema names no shell verb), and only then replaces the schema and the program, each by one rename; keys, roster, `authorized_keys`, `known_hosts` and the service definition are never touched. Resolves to `{action:"refreshed"|"current"|"absent"|"no-source"|"refused",reason?}`; never throws.
 * @see ../🧷️sidecars/🕸️mesh/🟨️.mjs `meshProvisionV1` */
export function refreshGateV1({from,environment=process.env,platform=process.platform,entry,source:explicit}){
 const bundled=join(from,"mesh-source"),source=explicit??(existsSync(join(bundled,"🟨️.mjs"))?bundled:join(from,"..","🧷️sidecars","🕸️mesh"));
 let program,schemaText,schema;
 let companions;
 try{program=readFileSync(join(source,"🟨️.mjs"),"utf8");schemaText=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8");schema=JSON.parse(schemaText);companions=readCompanionsV1(source,program);}catch{return {action:"no-source"};}
 const policy=schema.definitions?.Policy?.const,label={darwin:"macos",win32:"windows"}[platform]??"linux",relative=policy?.directory?.[label];
 if(typeof relative!=="string")return {action:"refused",reason:"the mesh schema names no mesh directory"};
 if(!meshVerbsClosedV1(policy))return {action:"refused",reason:"the mesh schema names a shell verb"};
 const directory=environment.SEMIO_FLEET_MESH_DIR??join(environment.HOME??environment.USERPROFILE??homedir(),...relative.split(/[\\/]/u)),installed=join(directory,"mesh.mjs"),installedSchema=join(directory,"mesh-schema.json");
 if(!existsSync(installed))return {action:"absent"};
 const gateVersion=text=>{const match=/export const meshGateVersionV1=(\d+);/u.exec(text);return match===null?0:Number(match[1]);};
 const body=program.replace('"./🧬️schema/🔣️.json"','"./mesh-schema.json"'),schemaBody=`${JSON.stringify(schema,null,1)}\n`;
 let held,heldSchema;try{held=readFileSync(installed,"utf8");heldSchema=readFileSync(installedSchema,"utf8");}catch{}
 if(policy.gateVersion!==gateVersion(program))return {action:"refused",reason:`the mesh program is gate version ${gateVersion(program)} and its schema names version ${policy.gateVersion??"none"}`};
 if(held!==undefined&&gateVersion(held)>gateVersion(program))return {action:"newer-kept"};
 if(held===body&&heldSchema===schemaBody&&companionsHeldV1(directory,companions)){putReaderV1(directory);sealGateV1(entry,source,sha(Buffer.from(`${body}\0${schemaBody}`)));return {action:"current"};}
 const gateCheckMs=Number(environment.SEMIO_FLEET_ENTRY_GATE_CHECK_MS)>0?Number(environment.SEMIO_FLEET_ENTRY_GATE_CHECK_MS):120_000;sweepRefreshCandidatesV1(directory,2*gateCheckMs);const candidate=join(directory,`.refresh-${randomBytes(6).toString("hex")}`);
 try{
  mkdirSync(candidate,{recursive:true});writeFileSync(join(candidate,"mesh.mjs"),body);writeFileSync(join(candidate,"mesh-schema.json"),schemaBody);putCompanionsV1(candidate,companions);putReaderV1(candidate);
  const ask=command=>{const run=spawnSync(process.execPath,[join(candidate,"mesh.mjs"),"gate","local"],{env:{...environment,SEMIO_FLEET_MESH_DIR:candidate,SSH_ORIGINAL_COMMAND:command},encoding:"utf8",timeout:gateCheckMs,windowsHide:true});let answer;try{answer=JSON.parse(run.stdout.trim().split("\n").filter(line=>line.startsWith("{")).pop());}catch{}return {status:run.status,answer,detail:`exit ${run.status??"none"}, signal ${run.signal??"none"}${run.error===undefined?"":`, ${String(run.error.message??run.error).slice(0,120)}`}${run.stderr?`, stderr ${String(run.stderr).trim().split("\n").slice(-2).join(" ").slice(0,200)}`:""}${answer===undefined?", no JSON answer":""}`};};
  const status=ask("status"),shell=ask("shell id");
  if(status.status!==0||status.answer?.ok!==true||status.answer.verb!=="status"||status.answer.result?.version!==1)return {action:"refused",reason:`the new gate does not answer a local status (${status.detail}; limit ${gateCheckMs} ms)`};
  if(shell.status!==77||shell.answer?.ok!==false||shell.answer.reason!=="verb-unknown")return {action:"refused",reason:`the new gate does not refuse shell as an unknown verb (${shell.detail})`};
  putReaderV1(directory);putCompanionsV1(directory,companions);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);
  sealGateV1(entry,source,sha(Buffer.from(`${body}\0${schemaBody}`)));
  return {action:"refreshed"};
 }catch(error){return {action:"refused",reason:text(error)};}
 finally{rmSync(candidate,{recursive:true,force:true});}
}

/** 🧯️ Imports `file` in a child process of this runtime and answers why it failed, `undefined` when every import resolves: the check before a code swap or a directed restart, whose refusal keeps the running daemon.
 * @see ../🧯️dry-import/🟦️.ts `dryImportRefusalV1` (the replica code keeps the same check for its own restarts) */
export function dryImportV1(file,{timeoutMs=30_000,runtime=process.execPath}={}){
 return new Promise(done=>{
  const code=`import(${JSON.stringify(pathToFileURL(file).href)}).then(()=>process.exit(0),error=>{console.error(String(error?.message??error).split("\\n")[0]);process.exit(1);})`;
  let text="",finished=false;
  const finish=reason=>{if(finished)return;finished=true;clearTimeout(timer);done(reason);};
  const child=spawn(runtime,["-e",code],{stdio:["ignore","ignore","pipe"]});
  const timer=setTimeout(()=>{child.kill("SIGKILL");finish("the import did not finish in time");},timeoutMs);
  child.stderr?.on("data",chunk=>{if(text.length<400)text+=String(chunk);});
  child.on("error",error=>finish(error.message));
  child.on("close",status=>finish(status===0?undefined:text.trim().split("\n")[0]||`the import ended with ${status}`));
 });
}

/** 🔗️ The relative specifiers of one source text, static (`from "./x"`, `import "./x"`, type-only imports left out: the transpiler erases them) and dynamic with a literal (`import("./x")`), as `{path,static}` rows. Twin of the `specifier` rule of `sealCodeV1`.
 * @see ../../🛡️resilience/🧱️attestation-support/🟦️.ts `importClosureV1` */
export function relativeImportsV1(text){
 const rows=[];
 for(const match of text.matchAll(/^[ \t]*(?:import|export)(?:\s+(?!type\b)|\s*(?=[{*]))[^"';]*?\bfrom\s*["'](\.{1,2}\/[^"']+)["']|^[ \t]*import\s*["'](\.{1,2}\/[^"']+)["']/gmu))rows.push({path:match[1]??match[2],static:true});
 for(const match of text.matchAll(/\bimport\s*\(\s*["'](\.{1,2}\/[^"']+)["']/gu))rows.push({path:match[1],static:false});
 return rows;
}

/** 📌️ The files of the code a worktree supervisor runs, as `{path,sha256}` rows below `root` with `/` separators: every source of the module (`🟦️.ts` and `📜️script.ts`, tests and installed packages left out, the rule of `moduleSourcesV1`), the code sidecar scripts its topology names and the closure of their relative imports (also those that leave the module). The supervisor loads the replica by a computed path, so the closure of the supervisor file alone is the supervisor and nothing it needs. */
function closureOfV1(root,moduleRel,script){
 const rows=new Map(),queue=[script],base=join(root,...moduleRel.split("/")),prefix=`${moduleRel}/`;
 const walk=directory=>{for(const item of readdirSync(directory,{withFileTypes:true})){if(item.name==="🧪️tests"||item.name==="node_modules"||item.name===".cache"||item.name===".git")continue;const path=join(directory,item.name);if(item.isDirectory())walk(path);else if(item.isFile()&&(item.name==="🟦️.ts"||item.name==="📜️script.ts"))queue.push(path);}};
 walk(base);
 try{for(const child of readJson(join(base,"🗺️topology","🔣️.json"))?.sidecars?.children??[])if(child.root==="code"&&typeof child.script==="string"&&child.script.startsWith(prefix)){const file=join(base,...child.script.slice(prefix.length).split("/"));if(existsSync(file))queue.push(file);}}catch{}
 const seen=new Set();
 while(queue.length>0){
  const file=queue.pop();if(seen.has(file))continue;seen.add(file);
  const data=readFileSync(file);rows.set(relative(root,file).split(sep).join("/"),sha(data));
  if(!/\.(?:ts|tsx|mts|mjs|js)$/u.test(file))continue;
  for(const record of relativeImportsV1(data.toString("utf8"))){const target=resolve(dirname(file),record.path);if(existsSync(target)&&statSync(target).isFile())queue.push(target);}
 }
 return [...rows].sort((left,right)=>left[0]<right[0]?-1:1).map(([path,sha256])=>({path,sha256}));
}

/** 🕳️ The files that the static relative imports of a sealed code name but the seal does not hold (`path` of the importing file, `target` of the missing one, relative to `files/`), from the sources that start the daemon (`sealEntriesV1` of the resilience module, below `moduleRoot` of the seal) and never through a type-only or a dynamic import (those are optional or load later): such a code fails at its first import, so it is skipped before it runs, whatever its hashes say. Twin of `missingStaticImportsV1`. Pure but for the files.
 * @see ../../🛡️resilience/🧱️attestation-support/🟦️.ts `missingStaticImportsV1` */
export function sealedMissingImportsV1(directory,entries=["🔁️replica/🛟️supervisor/🟦️.ts","🔁️replica/⌨️command/🟦️.ts","🛡️resilience/🟦️.ts","🩺️attest/🟦️.ts"]){
 const seal=readJson(join(directory,"sealed.json")),held=new Set((Array.isArray(seal?.files)?seal.files:[]).map(file=>file.path)),missing=[],seen=new Set();
 if(typeof seal?.moduleRoot!=="string")return missing;
 const queue=entries.map(path=>`${seal.moduleRoot}/${path}`).filter(path=>held.has(path));
 while(queue.length>0){
  const file=queue.pop();
  if(seen.has(file))continue;
  seen.add(file);
  if(!/\.(?:ts|tsx|mts|mjs|js)$/u.test(file))continue;
  let text;try{text=readFileSync(join(directory,"files",...file.split("/")),"utf8");}catch{continue;}
  for(const record of relativeImportsV1(text))if(record.static){const target=posix.normalize(posix.join(posix.dirname(file),record.path));if(held.has(target))queue.push(target);else missing.push({path:file,target});}
 }
 return missing;
}

export {closureOfV1 as closureRowsV1};
const closureDigestV1=rows=>sha(rows.map(row=>`${row.path}:${row.sha256}`).join("\n"));
const lastGoodDirectoryV1=entry=>join(entry,"last-good");

/** 📌️ Keeps the code that ran as the last good code: the closure of `script` as read now becomes `<entry>/last-good` (a sealed snapshot that `intact` checks) when it is the closure that was read at the start, so only code that was started and kept running is ever kept. */
export function keepLastGoodV1(entry,root,moduleRel,script,startedDigest,now=Date.now()){
 const rows=closureOfV1(root,moduleRel,script),digest=closureDigestV1(rows);
 if(digest!==startedDigest)return undefined;
 const target=lastGoodDirectoryV1(entry),current=readJson(join(target,"sealed.json"));
 if(current?.digest===digest&&intact(target)!==undefined)return digest;
 const part=join(entry,`.last-good-${process.pid}`);rmSync(part,{recursive:true,force:true});
 for(const row of rows){const to=join(part,"files",...row.path.split("/"));mkdirSync(dirname(to),{recursive:true});copyFileSync(join(root,...row.path.split("/")),to);}
 writeFileSync(join(part,"sealed.json"),JSON.stringify({version:1,digest,createdMs:now,moduleRoot:moduleRel,files:rows.map(row=>({path:row.path,bytes:statSync(join(root,...row.path.split("/"))).size,sha256:row.sha256}))}));
 rmSync(target,{recursive:true,force:true});renameSync(part,target);
 return digest;
}

/** 🌿️ How many origins must attest a generation of the store within the attest window for it to count as green without a pin (twin of `provenOriginsV1` of `../🛟️supervisor/🟦️.ts`). */
const provenOriginsV1=2;

/** 🧭️ The order in which the boot stage tries code once the worktree code fails its self-check: (1) the green store generations (pinned by the event pins or attested by `provenOriginsV1` origins) sealed after the newest local snapshot, pinned first, then more attestations, then newer, then digest, (2) the local snapshots newest first, (3) every other offer; a lagging machine moves to the newest green generation instead of the old code it ran before. Twin of `codeSourcePlanV1` in `../🛟️supervisor/🟦️.ts` and `code_source_plan` of its Rust crate; all play the same fixture.
 * @see ../🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json `codeSource` */
export function codeSourcePlanV1(locals,offers){
 const newest=locals.reduce((most,item)=>Math.max(most,item.createdMs),-1),byDigest=(left,right)=>left.digest<right.digest?-1:left.digest>right.digest?1:0;
 const first=offers.filter(offer=>(offer.pinned||offer.healthy>=provenOriginsV1)&&offer.createdMs>newest).sort((left,right)=>Number(right.pinned)-Number(left.pinned)||right.healthy-left.healthy||right.createdMs-left.createdMs||byDigest(left,right)),taken=new Set(first.map(offer=>offer.digest));
 const rest=offers.filter(offer=>!taken.has(offer.digest)).sort((left,right)=>right.healthy-left.healthy||right.createdMs-left.createdMs||byDigest(left,right));
 return [...first.map(offer=>({source:"store",digest:offer.digest})),...[...locals].sort((left,right)=>right.createdMs-left.createdMs||byDigest(left,right)).map(item=>({source:"snapshot",digest:item.digest})),...rest.map(offer=>({source:"store",digest:offer.digest}))];
}

function snapshotsOf(directories,entry,now){
 const refused=refusedOf(entry,now),found=new Map();
 for(const base of directories)try{
  for(const item of readdirSync(base,{withFileTypes:true})){
   if(!item.isDirectory()||!/^(?:[0-9a-f]{12}|[0-9a-f]{64})$/u.test(item.name))continue;
   const seal=readJson(join(base,item.name,"sealed.json")),digest=seal?.digest;
   if(typeof digest==="string"&&/^[0-9a-f]{64}$/u.test(digest)&&digest.startsWith(item.name)&&!refused.has(digest)&&!found.has(digest))found.set(digest,{digest,createdMs:Number(seal.createdMs)||0,directory:join(base,item.name)});
  }
 }catch{}
 return [...found.values()].sort((left,right)=>right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
}

async function storeOffers(store,entry,limits,now){
 try{
  const refused=refusedOf(entry,now),base=join(store,"v1","bootstrap","code"),attested=new Map(),offers=[];
  const names=(await timed(fs.readdir(base),limits.storeMs)).filter(name=>/^[0-9a-f]{64}$/u.test(name)&&!refused.has(name));
  const origins=await timed(fs.readdir(join(store,"v1","origins")),limits.storeMs).catch(()=>[]);
  for(const value of await Promise.all(origins.map(origin=>readJsonBoundedV1(join(store,"v1","origins",origin,"attest.json"),limits.storeMs))))if(typeof value?.code==="string"&&typeof value.wallMs==="number"&&now-value.wallMs<600_000)attested.set(value.code,(attested.get(value.code)??0)+1);
  const pins=(await readJsonBoundedV1(join(store,"v1","bootstrap","event-pins.json"),limits.storeMs))?.pins??{},top=Object.keys(pins).filter(key=>/^[0-9]+$/u.test(key)).map(Number).sort((left,right)=>right-left)[0],pinned=top===undefined?undefined:pins[String(top)];
  for(const [index,seal] of (await Promise.all(names.map(name=>readJsonBoundedV1(join(base,name,"sealed.json"),limits.storeMs)))).entries()){const name=names[index];if(seal?.digest===name)offers.push({digest:name,createdMs:Number(seal.createdMs)||0,directory:join(base,name),healthy:attested.get(name)??0,pinned:pinned===name});}
  return offers.sort((left,right)=>right.healthy-left.healthy||right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
 }catch{return [];}
}

/** 📌️ The floor of the fallback ladder: the `createdMs` of the code the store pins (highest key of `event-pins.json`, its `sealed.json` under `bootstrap/code`); `undefined` when no pin or no seal can be read, then no floor applies. */
export async function pinFloorV1(store,limits){
 try{
  const pins=(await readJsonBoundedV1(join(store,"v1","bootstrap","event-pins.json"),limits.storeMs))?.pins??{},top=Object.keys(pins).filter(key=>/^[0-9]+$/u.test(key)).map(Number).sort((left,right)=>right-left)[0];
  if(top===undefined||!/^[0-9a-f]{64}$/u.test(pins[String(top)]))return undefined;
  const created=Number((await readJsonBoundedV1(join(store,"v1","bootstrap","code",pins[String(top)],"sealed.json"),limits.storeMs))?.createdMs);
  return Number.isFinite(created)&&created>0?created:undefined;
 }catch{return undefined;}
}

/** 🚧️ Whether a sealed code may run as a fallback: never one created before the floor (`pinFloorV1`), so a worker whose worktree code does not start waits or takes the pinned code instead of running an ancient build that lacks the guards of the fleet. */
export const aboveFloorV1=(createdMs,floor)=>floor===undefined||createdMs>=floor;

/** 🧺️ The sealed codes this machine already holds, newest first, as the donors of the bytes of a code that is fetched: the local seals below `<worktree>/.cache/f/k` and `<entry>/code` (whatever their refusal or floor: only their bytes are used, never their code) and the last good copy. Never throws. */
export function donorDirectoriesV1(root,entry){
 const found=[];
 for(const base of [join(root,".cache","f","k"),join(entry,"code")])try{
  for(const item of readdirSync(base,{withFileTypes:true})){
   if(!item.isDirectory()||!/^(?:[0-9a-f]{12}|[0-9a-f]{64})$/u.test(item.name))continue;
   const seal=readJson(join(base,item.name,"sealed.json"));
   if(Array.isArray(seal?.files))found.push({directory:join(base,item.name),createdMs:Number(seal.createdMs)||0,rows:new Map(seal.files.map(file=>[file.path,file.sha256]))});
  }
 }catch{}
 const good=readJson(join(lastGoodDirectoryV1(entry),"sealed.json"));
 if(Array.isArray(good?.files))found.push({directory:lastGoodDirectoryV1(entry),createdMs:Number(good.createdMs)||0,rows:new Map(good.files.map(file=>[file.path,file.sha256]))});
 return found.sort((left,right)=>right.createdMs-left.createdMs);
}

/** 📥️ Fetches the sealed code of a store offer into `<entry>/code/<digest>`: per file the bytes come from the newest donor that holds the same path with the same sha256 (a copy of the disk, no round trip over the share), else from the store, and every file is checked against its hash before it is written, so a consecutive code that differs from the last one in a handful of files costs a handful of reads from the store and not the 4000 that a slow share took longer for than the pin of the fleet lived (the pin moved every half hour while a Linux worker was still reading the first). Answers the directory, or `undefined` when a file is missing, changed or unreadable. */
async function fetchOffer(entry,offer,limits,donors=[]){
 const target=join(entry,"code",offer.digest);
 if(intact(target)!==undefined)return target;
 const temporary=join(entry,"code",`.tmp-${randomBytes(8).toString("hex")}`);
 try{
  const sealText=await timed(fs.readFile(join(offer.directory,"sealed.json"),"utf8"),limits.storeMs),seal=JSON.parse(sealText);
  if(seal.digest!==offer.digest||!Array.isArray(seal.files)||seal.files.length===0)throw Error("bad seal");
  for(const file of seal.files){
   if(file.path.split("/").some(part=>part===".."||part===""))throw Error(`bad path ${file.path}`);
   const parts=file.path.split("/");let data;
   for(const donor of donors){
    if(donor.rows.get(file.path)!==file.sha256)continue;
    try{const local=await fs.readFile(join(donor.directory,"files",...parts));if(local.length===file.bytes&&sha(local)===file.sha256){data=local;break;}}catch{}
   }
   if(data===undefined){data=await timed(fs.readFile(join(offer.directory,"files",...parts)),limits.storeMs);if(data.length!==file.bytes||sha(data)!==file.sha256)throw Error(`changed ${file.path}`);}
   const destination=join(temporary,"files",...parts);
   await fs.mkdir(dirname(destination),{recursive:true});await fs.writeFile(destination,data);
  }
  await fs.writeFile(join(temporary,"sealed.json"),sealText);
  await fs.rm(target,{recursive:true,force:true});
  await fs.rename(temporary,target);
  return target;
 }catch{await fs.rm(temporary,{recursive:true,force:true}).catch(()=>{});return undefined;}
}

/** 🏃️ The run folders of `<worktree>/.cache/f/runs` the product bound lets go, with the bound of the disk-recovery schema (`Bounds.const.runRecords`: the newest `keepNewest` stay, clean runs go after `maximumAgeMilliseconds`, failed, lost and record-less ones after `failedMaximumAgeMilliseconds`), the same rule as `selectRunRecordsV1` of the run record; a run whose record says running and whose pid is alive is never touched. Pure but for the pid probe.
 * @see ../../../../📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts `selectRunRecordsV1` */
export function selectRunFoldersV1(entries,now,bound,alive){
 const pattern=new RegExp(bound.directoryPattern,"u"),idle=entries.filter(entry=>pattern.test(entry.name)&&!(entry.record?.state==="running"&&Number.isSafeInteger(entry.record.pid)&&entry.record.pid>0&&alive(entry.record.pid)));
 return idle.sort((first,second)=>second.newestMs-first.newestMs||(first.name<second.name?-1:1)).filter((entry,index)=>{
  const clean=entry.record?.state==="finished"&&entry.record.exitCode===0;
  return index>=bound.keepNewest&&now-entry.newestMs>(clean?bound.maximumAgeMilliseconds:bound.failedMaximumAgeMilliseconds);
 }).map(entry=>entry.name).sort();
}

/** 🧹️ Applies `selectRunFoldersV1` to the runs of a worktree; the bound is read from the disk-recovery schema of that worktree (nothing is removed when it is not there yet: no second rule), the newest time of a folder is the newest of the folder and its files. Answers the removed names; never throws. */
export function pruneRunsV1(worktree,now=Date.now(),alive=pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}}){
 try{
  const bound=readJson(join(worktree,"🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🌡️host-capacity","🧹️disk-recovery","🧬️schema","🔣️.json"))?.definitions?.Bounds?.const?.runRecords;
  if(bound===undefined||typeof bound.keepNewest!=="number")return [];
  const base=join(worktree,".cache","f","runs"),entries=readdirSync(base,{withFileTypes:true}).filter(item=>item.isDirectory()).map(item=>{
   bootProgressV1();const directory=join(base,item.name);let newestMs=statSync(directory).mtimeMs;
   try{for(const file of readdirSync(directory))newestMs=Math.max(newestMs,statSync(join(directory,file)).mtimeMs);}catch{}
   return {name:item.name,newestMs,record:readJson(join(directory,"run.json"))??null};
  }),gone=selectRunFoldersV1(entries,now,bound,alive);
  for(const name of gone){rmSync(join(base,name),{recursive:true,force:true});bootProgressV1();}
  return gone;
 }catch{return [];}
}

const progressBuffer=new Int32Array(new SharedArrayBuffer(16));

/** 👣️ One step of progress of this boot program, for the watchdog: the heartbeat of the event loop calls it every second and a long synchronous loop (pruning, removing) calls it for every item it finishes, so only a program that does neither is judged stalled. */
export const bootProgressV1=()=>{Atomics.add(progressBuffer,0,1);};

/** 🐕️ The watchdog of the boot program, a thread of its own: it judges progress, not speed. When neither the heartbeat of the event loop nor any `bootProgressV1` changed for `stallMs` (a file call that blocks for ever, for instance on a wedged mount, blocks the whole loop and nothing in the loop could report it), it writes `<entry>/stall.json` with the step the boot was in (read from `state.json`), the stalled time and the pid, and then ends the process (`kill` false only for a test); a boot that is slow but alive, or a long loop that advances, is never touched. Returns `{stop}`. */
/** ♻️ Whether the ready receipt of a worker that exited with 0 asks for a graceful reload: it names exactly this worker, says it is no longer waiting, carries the token this start issued, and has no other key. Pure.
 * @see ./🧪️tests/🐕️liveness.ts */
export function gracefulReloadV1(receipt,pid,token){
 return receipt?.pid===pid&&receipt.waiting===false&&receipt.reloadToken===token&&Object.keys(receipt).sort().join(",")==="pid,reloadToken,waiting";
}

/** 🐕️ One poll of the progress watchdog as a pure step: the counter moved since the last poll (progress, the clock restarts), or it did not and the silence reaches `stallMs` (then `stalledMs` names it, otherwise `null`). The worker thread runs this very function with the real clock; tests feed it any clock.
 * @see ./🧪️tests/🐕️liveness.ts */
export function watchdogVerdictV1({counter,last,since,now,stallMs}){
 if(counter!==last)return {last:counter,since:now,stalledMs:null};
 const stalledMs=now-since;
 return {last,since,stalledMs:stalledMs<stallMs?null:stalledMs};
}

export function startWatchdogV1({entry,pid=process.pid,stallMs,pollMs=1000,kill=true}){
 const heartbeat=setInterval(bootProgressV1,Math.max(10,Math.min(1000,Math.floor(stallMs/4))));heartbeat.unref?.();
 const code=`const {workerData,parentPort}=require("node:worker_threads"),fs=require("node:fs"),path=require("node:path");const a=new Int32Array(workerData.buffer);let last=Atomics.load(a,0),since=Date.now();
const verdictOf=${watchdogVerdictV1.toString()};
const timer=setInterval(()=>{const verdict=verdictOf({counter:Atomics.load(a,0),last,since,now:Date.now(),stallMs:workerData.stallMs});last=verdict.last;since=verdict.since;if(verdict.stalledMs===null)return;const stalled=verdict.stalledMs;
 let state={};try{state=JSON.parse(fs.readFileSync(path.join(workerData.entry,"state.json"),"utf8"));}catch{}
 const seconds=Math.round(stalled/1000),step=state.step??null,record={version:1,pid:workerData.pid,atMs:Date.now(),stalledMs:stalled,step,stepAgeMs:typeof state.stepSinceMs==="number"?Date.now()-state.stepSinceMs:null,bootVersion:state.bootVersion??null,reason:{en:"The boot program made no progress for "+seconds+" s (a blocking file call?) in step "+(step??"none")+"; it was ended.",de:"Das Boot-Programm hat "+seconds+" s lang keinen Fortschritt gemacht (blockierender Dateiaufruf?) im Schritt "+(step??"keiner")+"; es wurde beendet."}};
 try{const file=path.join(workerData.entry,"stall.json"),tmp=file+"."+workerData.pid+".tmp";fs.writeFileSync(tmp,JSON.stringify(record));fs.renameSync(tmp,file);}catch{}
 parentPort.postMessage(record);clearInterval(timer);if(workerData.kill)process.kill(workerData.pid,"SIGKILL");},workerData.pollMs);`;
 const worker=new Worker(code,{eval:true,workerData:{buffer:progressBuffer.buffer,stallMs,pollMs,entry,pid,kill}});
 worker.unref?.();worker.on("error",()=>{});
 return {stop:()=>{clearInterval(heartbeat);try{void worker.terminate();}catch{}},worker};
}

/** 🫀️ Whether the daemon a lock record names lives: the identity verdict of the gate (pid and creation time, never the bare pid) with `ports` for tests; without the gate's module only a lock whose heartbeat is fresh counts.
 * @see ../🧷️sidecars/🕸️mesh/🫀️holder/🟨️.mjs `holderAliveV1` */
export function holderAliveV1(record,ports={}){
 if(holder!==undefined)return holder.holderAliveV1(record,ports);
 return Number.isSafeInteger(record?.pid)&&record.pid>0&&(ports.ageMs===undefined||ports.ageMs<=60_000);
}

/** 🔒️ Reads the `daemon.lock` of a worktree without ever blocking: the file is opened non-blocking and must be a regular file (a FIFO or a device would block a plain read for ever). Answers `{state,pid,startMs,ageMs}` with `state` one of `record` (a lock naming `pid`), `absent`, `invalid` (no pid), `not-regular` (names the kind in `kind`) or `unreadable`; a held lock never blocks this read, the lock is created exclusively and never locked with flock. */
export function lockHolderV1(worktree){
 const file=join(worktree,".cache","f","daemon.lock");let handle;
 try{
  handle=openSync(file,fsConstants.O_RDONLY|(fsConstants.O_NONBLOCK??0));
  const info=fstatSync(handle);
  if(!info.isFile())return {state:"not-regular",pid:null,kind:info.isFIFO()?"fifo":info.isSocket()?"socket":info.isDirectory()?"directory":"device"};
  const value=JSON.parse(readFileSync(handle,"utf8")),pid=value?.pid;
  return Number.isInteger(pid)&&pid>0?{state:"record",pid,startMs:Number.isSafeInteger(value.startMs)&&value.startMs>0?value.startMs:null,ageMs:Math.max(0,Date.now()-info.mtimeMs)}:{state:"invalid",pid:null};
 }catch(error){return error?.code==="ENOENT"?{state:"absent",pid:null}:{state:"unreadable",pid:null};}
 finally{if(handle!==undefined)try{closeSync(handle);}catch{}}
}

/** 🧽️ Clears `<worktree>/.cache/f/tmp` (half-copied files that only `Replica::open` of a later daemon removed, several GiB on a full disk) when no daemon of the worktree is alive (`daemon.lock` names no live pid); only that folder, only its content, and every item counts as progress. Answers the number removed, or `null` when a daemon is alive; never throws. */
export function clearReplicaTmpV1(worktree,alive=holderAliveV1){
 try{
  const holder=lockHolderV1(worktree);
  if(holder.state==="not-regular"||holder.state==="unreadable"||holder.state==="record"&&alive({pid:holder.pid,startMs:holder.startMs},{ageMs:holder.ageMs}))return null;
  const base=join(worktree,".cache","f","tmp");let removed=0;
  for(const item of readdirSync(base)){rmSync(join(base,item),{recursive:true,force:true});removed++;bootProgressV1();}
  return removed;
 }catch{return 0;}
}

/** 🧹️ Keeps the `keep` newest adopted or channel code seals of `<entry>/code` and removes the older ones and stale `.tmp-*` staging; the boot loop runs it before every start so that machines that run the native daemon, whose snapshot path never prunes, do not collect one seal of thousands of files per adopt. */
export function pruneSnapshots(entry,keep){
 try{
  const base=join(entry,"code"),all=readdirSync(base,{withFileTypes:true}).filter(item=>item.isDirectory()&&/^[0-9a-f]{64}$/u.test(item.name)).map(item=>({name:item.name,time:statSync(join(base,item.name)).mtimeMs})).sort((left,right)=>right.time-left.time);
  for(const old of all.slice(keep)){rmSync(join(base,old.name),{recursive:true,force:true});bootProgressV1();}
  for(const item of readdirSync(base,{withFileTypes:true}))if(item.name.startsWith(".tmp-")&&Date.now()-statSync(join(base,item.name)).mtimeMs>3_600_000)rmSync(join(base,item.name),{recursive:true,force:true});
 }catch{}
}

/** 🧮️ The constants of the escalating kill limit (twin of `BLOCK_KILL_POLICY_V1` of `../🛟️supervisor/🟦️.ts`): how long a record of a blocked end counts as the streak of the next start, and how often the limit doubles at most.
 * @see ../🛟️supervisor/🧬️schema/🔣️.json `Policy` */
export const blockKillPolicyV1=Object.freeze({streakWindowMs:3_600_000,maximumDoublings:6});

/** 🔁️ How many blocked ends in a row the record of the last one stands for: its `streak` while it is younger than the window, else 0 (twin of `blockedStreakV1` of the supervisor; both play `blockKill` of its fixture). Pure.
 * @see ../🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json */
export function blockedStreakV1(record,nowMs,windowMs=blockKillPolicyV1.streakWindowMs){
 if(record===undefined||record===null||typeof record.wallMs!=="number"||!Number.isFinite(record.wallMs)||nowMs-record.wallMs>=windowMs||nowMs<record.wallMs)return 0;
 return Number.isInteger(record.streak)&&record.streak>0?record.streak:1;
}

/** 📈️ The lag of the event loop at which a running daemon is ended: `killMs` doubled once per blocked end in a row, at most `maximumDoublings` times and never above `readyMs` (twin of `blockKillLimitV1` of the supervisor). Pure. */
export function blockKillLimitV1(killMs,readyMs,streak,maximumDoublings=blockKillPolicyV1.maximumDoublings){
 return killMs<=0?killMs:Math.min(Math.max(killMs,readyMs),killMs*2**Math.min(Math.max(0,streak),maximumDoublings));
}

/** 🩻️ What a blocked process of Linux or Windows says about itself where there is no `sample` (twin of `blockedEvidenceV1` of the supervisor): the thread table and, on Linux, the memory and I/O the kernel counts for it and the pressure of the machine, written to `file`; answers whether it wrote. Never throws. */
export async function blockedEvidenceV1(pid,file,milliseconds,platform=process.platform){
 try{
  const read=path=>{try{return readFileSync(path,"utf8").trim();}catch{return "unavailable";}};
  const run=(command,args)=>new Promise(done=>{
   let out="",finished=false,proc;
   const finish=text=>{if(finished)return;finished=true;clearTimeout(timer);done(text);};
   const timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(`${out}\nunavailable: ${command} did not answer within ${milliseconds} ms`);},milliseconds);
   try{proc=spawn(command,args,{stdio:["ignore","pipe","pipe"],windowsHide:true});}catch(error){finish(`unavailable: ${String(error)}`);return;}
   proc.stdout?.on("data",chunk=>{out+=chunk.toString("utf8");});proc.stderr?.on("data",chunk=>{out+=chunk.toString("utf8");});
   proc.on("error",error=>{finish(`unavailable: ${error.message}`);});proc.on("close",()=>{finish(out);});
  });
  let threads;
  if(platform==="win32")threads=await run("powershell.exe",["-NoProfile","-NonInteractive","-Command",`Get-Process -Id ${pid} | Select-Object -ExpandProperty Threads | Format-Table Id,ThreadState,WaitReason,StartTime -AutoSize | Out-String -Width 200`]);
  else try{threads=readdirSync(`/proc/${pid}/task`).map(task=>{const field=name=>read(`/proc/${pid}/task/${task}/${name}`);return `thread ${task} comm=${field("comm")} wchan=${field("wchan")} stat=${field("stat").split(" ").slice(2,3).join("")}\n${field("stack")}`;}).join("\n");}catch(error){threads=`unavailable: ${String(error)}`;}
  const parts=[`pid ${pid} platform ${platform} at ${new Date().toISOString()}`,threads];
  if(platform==="linux")for(const path of [`/proc/${pid}/status`,`/proc/${pid}/io`,`/proc/${pid}/stat`,"/proc/pressure/cpu","/proc/pressure/memory","/proc/pressure/io","/proc/loadavg"])parts.push(`--- ${path}\n${read(path)}`);
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(file,parts.join("\n")+"\n");
  return true;
 }catch{return false;}
}

function sampled(pid,file,milliseconds){
 return new Promise(done=>{
  if(process.platform!=="darwin"){void blockedEvidenceV1(pid,file,milliseconds).then(done);return;}
  let finished=false,timer,proc;
  const finish=ok=>{if(finished)return;finished=true;clearTimeout(timer);done(ok);};
  try{proc=spawn("sample",[String(pid),"3","-file",file],{stdio:"ignore",windowsHide:true});}catch{done(false);return;}
  timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(false);},milliseconds);
  proc.on("error",()=>{finish(false);});
  proc.on("close",code=>{finish(code===0&&existsSync(file));});
 });
}

async function recordBlock(root,pid,beat,reason){
 const boot=join(root,".cache","f","boot"),previous=readJson(restartFile(root)),count=(typeof previous?.count==="number"?previous.count:0)+1,streak=blockedStreakV1(previous,Date.now())+1,name=`loop-blocked-${pid}.sample.txt`;
 const write=sample=>{try{writeAtomic(restartFile(root),JSON.stringify({version:1,count,streak,pid,wallMs:Date.now(),lagMs:beat.lagMs??0,phase:beat.phase??"run",reason,activity:beat.activity??null,sample}));}catch{}};
 write(null);
 if(await sampled(pid,join(boot,name),10_000)){write(name);try{copyFileSync(join(boot,name),join(boot,"loop-blocked-sample.txt"));}catch{}}
 try{for(const stale of readdirSync(boot).filter(item=>/^loop-blocked-\d+\.sample\.txt$/u.test(item)&&item!==name).sort().slice(0,-2))rmSync(join(boot,stale),{force:true});}catch{}
}

function upgradeV1(context){
 const box=context.upgrade,environment=context.environment??process.env;
 if(box===undefined||engineWordV1(context.entry)!=="auto")return false;
 if(box.ready){if(nativeEngineV1(context.entry,context.root,environment)!==undefined)return true;box.ready=false;}
 if(!box.running&&Date.now()-box.at>=context.limits.gateRetryMs){
  box.running=true;box.at=Date.now();
  gateNativeV1(context.entry,nativeReleaseHeldV1(context.root)?undefined:context.storeRoot(),environment,context.limits,context.say).then(ok=>{box.ready=ok;},()=>{}).finally(()=>{box.running=false;});
 }
 return false;
}

/** 🧯️ Why a running native daemon does not hand over to a newer published binary yet (`Hold` of the native schema, twin of `upgrade_hold`): `rebaseline` while a receive-only catch-up runs and its marker is younger than `rebaselineHoldMaximumMilliseconds` (`rebaselineAgeMs`, `null` without a marker in force: a catch-up that outlives the bound is the fault a newer binary may repair, so it is never held for good), `dwell` while the daemon is younger than `takeoverDwellMilliseconds`, `quiet` while the newest record is younger than `takeoverQuietMilliseconds`, else `null`.
 * @see ../../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `hold` */
export function nativeUpgradeHoldV1({uptimeMs,topPublishedAtMs,rebaselineAgeMs,nowMs},policy=nativePublicationV1){
 if(rebaselineAgeMs!==null&&rebaselineAgeMs<policy.rebaselineHoldMaximumMilliseconds)return "rebaseline";
 if(uptimeMs<policy.takeoverDwellMilliseconds)return "dwell";
 if(Math.max(0,nowMs-topPublishedAtMs)<policy.takeoverQuietMilliseconds)return "quiet";
 return null;
}

/** 🔎️ How long the worktree is in a receive-only rebaseline that is not yet resynced (`boot/rebaseline.json` without `boot/resynced.json`): the milliseconds since the modification time of the marker (never negative), `null` when none is in force. */
export function rebaselineAgeV1(worktree,nowMs=Date.now()){
 const boot=join(worktree,".cache","f","boot");
 if(existsSync(join(boot,"resynced.json")))return null;
 try{return Math.max(0,Math.floor(nowMs-statSync(join(boot,"rebaseline.json")).mtimeMs));}catch{return null;}
}

/** 🔎️ Whether a rebaseline is in force at all, whatever its age (`rebaselineAgeV1` is not `null`). */
export const rebaseliningV1=worktree=>rebaselineAgeV1(worktree)!==null;

/** 🏅️ Whether a running native daemon promotes the record it runs (`Verification` of the native schema, `VerifyCase` of its fixture; twin of `promotion_due`): not promoted yet, the binary the daemon was started from, healthy, no rebaseline in force and a run of at least `promotionDwellMilliseconds`.
 * @see ../../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `verify` */
export const nativePromotionDueV1=({uptimeMs,running,sha256,healthy,promoted,rebaselineAgeMs},policy=nativePublicationV1)=>!promoted&&running!==null&&running===sha256&&healthy===true&&rebaselineAgeMs===null&&uptimeMs>=policy.promotionDwellMilliseconds;

/** 🛰️ The takeover of a newer published native binary by a running native daemon, looked at every `takeoverMs` once the daemon is ready (never while it starts, never at the same time as another look): the newest verified binary is staged behind its record and its self-check (`upgradeNativeFromStoreV1`, which is the health gate: a binary that fails is not staged and not tried again before `gateRetryMs`) and only then the caller hands the daemon over by a graceful reload. A binary that is installed is current, so there is one takeover per published binary. A binary installed by someone else (an install, a flight) is not newer than the store, but it is not the one that runs: when the installed binary passes its gate and differs from the one this daemon was started from (`launched`), the daemon hands over to it as well. Answers true once, after a binary was staged or found replaced. */
function takeoverV1(context,launched,startedAt){
 const box=context.takeover,environment=context.environment??process.env,store=context.storeRoot();
 if(box===undefined||context.limits.takeoverMs<=0||store===undefined)return false;
 if(box.staged){box.staged=false;return true;}
 if(box.running||Date.now()-box.at<context.limits.takeoverMs||!nativeUpgradeAllowedV1(context.entry,environment))return false;
 if(installedReplacedV1(context.entry,launched)){box.at=Date.now();return true;}
 if(nativeReleaseHeldV1(context.worktree)){box.at=Date.now();return false;}
 box.running=true;box.at=Date.now();
 const uptimeMs=Date.now()-startedAt,rebaselineAgeMs=rebaselineAgeV1(context.worktree),gate=readJson(gateFileV1(context.entry));
 promoteVerifiedNativeV1(store,{launched,uptimeMs,rebaselineAgeMs,healthy:gate?.ok===true&&gate.sha256===launched,flight:`dwell:${originOf(context.worktree)?.originId??"unknown"}`.slice(0,128),milliseconds:context.limits.storeMs,policy:{promotionDwellMilliseconds:context.limits.promotionDwellMs}}).then(promoted=>{if(promoted)context.say(`The native binary ${launched.slice(0,12)} ran healthy for ${Math.round(uptimeMs/60000)} min and is promoted for the fleet / Die native Binärdatei ${launched.slice(0,12)} lief ${Math.round(uptimeMs/60000)} min gesund und ist für die Flotte befördert`);},()=>{}).then(()=>upgradeNativeFromStoreV1(context.entry,store,environment,context.limits,context.say,Date.now(),{uptimeMs,rebaselineAgeMs,policy:{takeoverDwellMilliseconds:context.limits.takeoverDwellMs,takeoverQuietMilliseconds:context.limits.takeoverQuietMs,rebaselineHoldMaximumMilliseconds:context.limits.rebaselineHoldMaxMs}})).then(result=>{
  if(result.action==="staged")box.staged=true;
  else if(result.action==="refused"&&typeof result.digest==="string")box.at=Date.now()+Math.max(0,context.limits.gateRetryMs-context.limits.takeoverMs);
 }).catch(()=>{}).finally(()=>{box.running=false;});
 return false;
}

/** 🔁️ Whether the installed native binary passes its health gate and is not the binary (`launched`, sha256) a running daemon was started from. */
function installedReplacedV1(entry,launched){
 if(launched===undefined)return false;
 const installed=fileShaV1(nativeFileV1(entry)),gate=readJson(gateFileV1(entry));
 return installed!==undefined&&installed!==launched&&gate?.ok===true&&gate.sha256===installed;
}

function launch(spec,context){
 const {root,moduleRel,environment,limits,signal,state,say}=context;
 return new Promise(done=>{
  const boot=join(root,".cache","f","boot"),beatFile=join(boot,"beat.json"),readyFile=join(boot,"ready.json"),startedAt=Date.now(),replica=join(root,...moduleRel.split("/"),"🔁️replica"),reloadToken=randomBytes(16).toString("hex");
  let faultCleared=false,ready=false,waiting=false,stopping=false,switching=false,finished=false,recording=false,killed="",termTimer,ownedBeat,ownedBeatAt=startedAt,progressKey="",progressAt=startedAt;
  let directed,directing=false,directedAt=0,refreshAt=startedAt,channelAt=startedAt,channeling=false,refreshing=false,chain=Promise.resolve();const refusedSeen=new Set();
  const launched=spec.native===undefined?undefined:fileShaV1(spec.native.command);
  const command=spec.native===undefined?process.execPath:spec.native.command,args=spec.native===undefined?[spec.script,"--boot-child",...context.args]:spec.native.args;
  const proc=spawn(command,args,{cwd:spec.native===undefined&&existsSync(replica)?replica:root,env:{...environment,SEMIO_FLEET_ENTRY:"boot",SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_BOOT_BASE:spec.base,SEMIO_FLEET_BOOT_SOURCE:spec.source,SEMIO_FLEET_BOOT_REASON:spec.reason,SEMIO_FLEET_BOOT_FORCE:spec.force?"1":"",SEMIO_FLEET_BOOT_RELOAD_TOKEN:reloadToken,...spec.watch===undefined?{}:{SEMIO_FLEET_CODE_WATCH:spec.watch}},stdio:["ignore","pipe","pipe"],windowsHide:true});
  const tail=[],keepTail=chunk=>{for(const line of String(chunk).split("\n")){if(line.trim()!=="")tail.push(line.replace(/\r$/u,""));}if(tail.length>bootFaultTailLinesV1)tail.splice(0,tail.length-bootFaultTailLinesV1);};
  const out=stampedWriterV1(text=>process.stdout.write(text)),err=stampedWriterV1(text=>process.stderr.write(text));
  proc.stdout?.on("data",chunk=>out.push(chunk));proc.stderr?.on("data",chunk=>{keepTail(chunk);err.push(chunk);});proc.once("close",()=>{out.flush();err.flush();state.set({child:null});});
  const pid=proc.pid??0;state.set({child:{pid:proc.pid??null,startedMs:startedAt,native:spec.native!==undefined}});
  const killLimitMs=blockKillLimitV1(limits.killMs,limits.readyMs,blockedStreakV1(readJson(restartFile(root)),startedAt));
  const kill=(why,beat,reason)=>{
   killed=killed||why;
   if(beat!==undefined&&reason!==undefined&&beat.phase==="run"){
    if(recording)return;
    recording=true;
    recordBlock(root,pid,beat,reason).catch(()=>{}).finally(()=>{if(!finished&&!stopping)try{proc.kill("SIGKILL");}catch{}});
    return;
   }
   try{proc.kill("SIGKILL");}catch{}
  };
  const watch=setInterval(()=>{
   const seen=readJson(beatFile),marker=readJson(readyFile),now=Date.now();
   if(marker?.pid===pid){ready=marker.waiting!==true;waiting=marker.waiting===true;}
   if(seen?.pid===pid&&Number.isFinite(seen.wallMs)&&seen.wallMs>=ownedBeatAt&&seen.wallMs<=now){ownedBeat=seen;ownedBeatAt=seen.wallMs;}
   const beat=ownedBeat;
   if(beat!==undefined){
    const key=`${beat.turns??""}|${beat.step??beat.activity??""}|${beat.done??""}`;
    if(key!==progressKey){progressKey=key;progressAt=now;}
    if(beat.phase==="run")ready=true;
    if(ready&&!faultCleared){faultCleared=true;void clearBootFaultV1(context.root??root,limits);}
    if(!stopping&&now-ownedBeatAt>limits.silentMs)kill("the watchdog of the daemon fell silent",beat,"silent");
    else if(!stopping&&beat.phase==="run"&&(beat.lagMs??0)>=killLimitMs&&(spec.native===undefined||now-progressAt>=limits.nativeKillMs))kill(`the event loop was blocked for ${Math.round((beat.lagMs??0)/1000)} s${beat.activity===undefined||beat.activity==="idle"?"":` in ${beat.activity}`}`,beat,"blocked");
   }
   if(!stopping&&!finished&&!directing&&now-directedAt>=envMs(environment,"SEMIO_FLEET_ENTRY_DIRECTIVE_MS",5000,50)){
    directedAt=now;directing=true;
    readDirective(root,limits.storeMs).then(found=>{
     if(found===undefined||stopping)return;
     if(found.verdict.kind==="due")begin(found.verdict.directive);
     else if(found.verdict.kind==="refused"&&!refusedSeen.has(found.digest)){refusedSeen.add(found.digest);void publish({version:1,originId:originOf(root)?.originId??"unknown",sequence:found.sequence,by:found.by,state:"refused",classification:"refused-directive",pid:process.pid,atMs:Date.now(),exitCode:null,forced:false,reason:found.verdict.why,message:directedMessageV1("refused",found.sequence,found.by,found.verdict.why)});}
    }).catch(()=>{}).finally(()=>{directing=false;});
   }
   if(!stopping&&!finished&&ready&&!channeling&&now-channelAt>=limits.channelIntervalMs){
    channelAt=now;channeling=true;
    bootChannelV1({entry:context.entry,store:context.storeRoot(),worktree:context.worktree,moduleRel:context.moduleRel,environment,limits,say,signal:context.signal}).catch(()=>{}).finally(()=>{channeling=false;});
   }
   if(!stopping&&!finished&&ready&&now-refreshAt>=envMs(environment,"SEMIO_FLEET_ENTRY_REFRESH_MS",60_000,50)){
    refreshAt=now;
    if(bootRefreshDueV1(context.entry)){refreshing=true;say("A newer boot program is installed: the daemon is stopped and this boot stage exits to be started again from it / Ein neueres Boot-Programm ist installiert: der Daemon wird beendet und diese Boot-Stufe endet, um daraus neu zu starten");stop();}
   }
   if(spec.native!==undefined&&!stopping&&!finished&&ready&&!waiting&&takeoverV1(context,launched,startedAt)){switching=true;say("A newer native binary was published and passed its self-check, the daemon hands over to it / Eine neuere native Binärdatei wurde veröffentlicht und hat ihren Selbsttest bestanden, der Daemon übergibt an sie");stop();}
   if(spec.native===undefined&&!stopping&&!finished&&upgradeV1(context)){switching=true;say("The native daemon passed its health gate, the script daemon hands over to it / Der native Daemon hat seine Gesundheitsprüfung bestanden, der Skript-Daemon übergibt an ihn");stop();}
   if((ready||waiting)&&state.get().phase==="starting")state.set({phase:waiting?"waiting":"running"});
   if(!ready&&!waiting&&now-startedAt>limits.readyMs&&!stopping)kill(`the daemon was not ready after ${Math.round(limits.readyMs/1000)} s`);
  },Math.max(10,Math.min(1000,limits.pollMs)));
  const halt=graceMs=>{
   if(stopping||finished)return;
   stopping=true;
   try{proc.kill("SIGTERM");}catch{}
   termTimer=setTimeout(()=>{kill("did not stop within the grace period");},graceMs);
  };
  const stop=()=>{halt(limits.graceMs);};
  const publish=outcome=>chain=chain.then(()=>publishDirected(root,outcome,limits.storeMs));
  const outcomeOf=(directive,state,exitCode,forced)=>({version:1,originId:directive.originId,sequence:directive.sequence,by:directive.by,state,classification:"directed-restart",pid:process.pid,atMs:Date.now(),exitCode,forced,reason:directive.reason,message:directedMessageV1(state,directive.sequence,directive.by)});
  const begin=directive=>{
   if(stopping||finished)return;
   try{if(directive.mode==="adopt-store")writeAtomic(adoptStoreFile(root),JSON.stringify({version:1,sequence:directive.sequence,by:directive.by,atMs:Date.now()}));if(directive.mode==="rebaseline"||directive.mode==="adopt-store")writeAtomic(rebaselineFile(root),JSON.stringify({version:1,sequence:directive.sequence,by:directive.by,atMs:Date.now()}));writeAtomic(handledFile(root),JSON.stringify({version:1,sequence:directive.sequence}));}catch{return;}
   const proceed=()=>{
    if(stopping||finished)return;
    directed=directive;
    void publish(outcomeOf(directive,"stopping",null,false));
    say(`Directed restart ${directive.sequence} of ${directive.by}: stopping the daemon, the boot stage exits and is started again (not a watchdog kill) / Angewiesener Neustart ${directive.sequence} von ${directive.by}: der Daemon wird beendet, die Boot-Stufe endet und wird neu gestartet (kein Wächter-Abschuss)`);
    halt(directive.drainMs??limits.graceMs);
   };
   const target=supervisorOf(root,moduleRel);
   if(target===undefined||context.dryImport===false){proceed();return;}
   dryImportV1(target,{timeoutMs:limits.dryImportMs}).then(reason=>{
    if(reason===undefined){proceed();return;}
    if(stopping||finished)return;
    const finding={code:"swap-refused",digest:"",reason,en:`The worktree code does not import (${reason}); the directed restart ${directive.sequence} is refused and the running daemon stays`,de:`Der Code des Arbeitsverzeichnisses lässt sich nicht importieren (${reason}); der angewiesene Neustart ${directive.sequence} wird verweigert und der laufende Daemon bleibt`};
    say(`${finding.en} / ${finding.de}`);
    state.set({finding});
    void publish({...outcomeOf(directive,"refused",null,false),classification:"refused-directive",message:directedMessageV1("refused",directive.sequence,directive.by,`dry-import: ${reason}`)});
   },()=>proceed());
  };
  if(signal.aborted)stop();else signal.addEventListener("abort",stop,{once:true});
  const end=outcome=>{if(finished)return;finished=true;clearInterval(watch);clearTimeout(termTimer);signal.removeEventListener("abort",stop);rmSync(beatFile,{force:true});rmSync(readyFile,{force:true});done(Object.defineProperty(outcome,"tail",{value:tail.slice(),enumerable:false}));};
  proc.on("error",error=>{end({kind:"early",code:1,reason:`could not start: ${error.message}`});});
  proc.on("exit",(code,name)=>{
   const status=code??(name===null?1:128+({SIGTERM:15,SIGINT:2,SIGKILL:9,SIGHUP:1}[name]??0)||1),uptime=Date.now()-startedAt;
   if(stopping&&directed!==undefined){void publish(outcomeOf(directed,"stopping",code,killed!=="")).finally(()=>{end({kind:"exit",code:75});});return;}
   if(stopping&&refreshing)return end({kind:"exit",code:75});
   if(stopping)return end(switching?{kind:"reload"}:{kind:"exit",code:killed===""?code??0:status});
   if(code===0){const receipt=readJson(readyFile);if(gracefulReloadV1(receipt,pid,reloadToken))return end({kind:"reload"});}
   if(code===0||code===74||code===75)return end({kind:"exit",code});
   if(!ready||uptime<limits.earlyMs)return end({kind:"early",code:status,reason:killed===""?`exit ${status}`:killed,uptime});
   if(killed!=="")say(`The daemon was ended (${killed}) / Der Daemon wurde beendet (${killed})`);
   return end({kind:"exit",code:status,killed});
  });
 });
}

const nativeFileV1=entry=>join(entry,"native",process.platform==="win32"?"repo.exe":"repo");
const gateFileV1=entry=>join(entry,"native","gate.json");
/** 🧭️ The publication target of this machine (`<os>-<arch>`, twin of `target` of the native crate). */
export const targetV1=()=>`${{darwin:"darwin",win32:"win32"}[process.platform]??"linux"}-${{arm64:"aarch64",x64:"x86_64",ia32:"x86"}[process.arch]??process.arch}`;
const fileShaV1=file=>{try{return sha(readFileSync(file));}catch{return undefined;}};
const engineWordV1=entry=>{try{return readFileSync(join(entry,"engine"),"utf8").trim()||"auto";}catch{return "auto";}};

/** 🦀️ The native daemon of this machine. The word of the file `engine` of the entry directory chooses: `script` runs the script daemon, `rust` forces the native one (the binary `SEMIO_FLEET_REPO` names, else `native/repo`), anything else, also no file, is `auto`: the native binary `native/repo` runs only while the health gate (`native/gate.json`) holds a pass for exactly this binary, otherwise the script daemon runs. The result is the command `repo replica run --handover` for the worktree, or `undefined`. */
export function nativeEngineV1(entry,root,environment=process.env){
 const word=engineWordV1(entry),own=nativeFileV1(entry);
 let candidates;
 if(word==="script")return undefined;
 if(word==="rust")candidates=[...environment.SEMIO_FLEET_REPO===undefined?[]:[environment.SEMIO_FLEET_REPO],own];
 else{const gate=readJson(gateFileV1(entry));candidates=gate?.ok===true&&gate.sha256===fileShaV1(own)?[own]:[];}
 const command=candidates.find(file=>{try{return statSync(file).isFile();}catch{return false;}});
 return command===undefined?undefined:{command,args:["replica","run","--handover","--worktree",root]};
}

/** 🔬️ The self-check of a native binary: `{failure,digest}`, `failure` undefined when it passed, `digest` the digest of the native sources the binary reports in its `SelfCheck` record (null for a build that embeds none). */
function selfCheckRecordV1(file,limits,environment){
 return new Promise(done=>{
  const env={...environment};for(const name of ["SEMIO_FLEET_ENTRY","SEMIO_FLEET_ENTRY_DIR","SEMIO_FLEET_BOOT_ROOT"])delete env[name];
  let out="",finished=false,proc,timer;
  const finish=(failure,digest=null)=>{if(finished)return;finished=true;clearTimeout(timer);done({failure,digest});};
  try{proc=spawn(file,["replica","self-check","--boot-seconds",String(Math.max(1,Math.round(limits.gateMs/1500)))],{env,stdio:["ignore","pipe","ignore"]});}catch(error){return finish(`self-check could not start: ${text(error)}`);}
  timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(`self-check timed out after ${Math.round(limits.gateMs/1000)} s`);},limits.gateMs);
  proc.stdout.on("data",chunk=>{out+=chunk;});
  proc.on("error",error=>finish(`self-check could not start: ${error.message}`));
  proc.on("exit",code=>{
   const record=out.trim().split("\n").reverse().map(line=>{try{return JSON.parse(line);}catch{return undefined;}}).find(item=>item!==undefined);
   if(code===0&&record?.ok===true)finish(undefined,typeof record.digest==="string"&&/^[a-f0-9]{64}$/u.test(record.digest)?record.digest:null);
   else finish(`self-check failed: ${record?.error??`exit ${code}`}`);
  });
 });
}

const selfCheckV1=async(file,limits,environment)=>(await selfCheckRecordV1(file,limits,environment)).failure;

const writeGateV1=(entry,value)=>{try{writeAtomic(gateFileV1(entry),JSON.stringify({version:1,...value,atMs:Date.now()}));}catch{}};

/** 🚚️ Stages `file` as the native daemon binary of `entry` (twin of `stage` of `🔄️native/🦀️.rs`): it is copied next to the installed binary as a fresh file, must pass its self-check, then replaces `native/repo` by a rename (a new inode, never an in-place overwrite, which the operating system kills a running or signed binary for; where a running file cannot be replaced the old one is moved aside first), `native/repo.digest` names the digest of the native sources the binary was built from (the digest it reports in its self-check, else the one of its record in `expect`, else the sha256 of its bytes) and `native/gate.json` records the pass. A binary identical to the installed one changes nothing. `expect` (`{sha256,sourceDigest}` of a published record) must match the bytes and the reported sources. Resolves to `{action:"current"|"staged"|"refused",digest,sourceDigest,reason?}`; a refused binary leaves the installed one untouched. */
export async function stageNativeV1(entry,file,environment,limits,say=()=>{},expect=undefined){
 let data=expect?.data;
 if(data===undefined)try{data=readFileSync(file);}catch(error){return {action:"refused",digest:null,sourceDigest:null,reason:`the binary cannot be read: ${text(error)}`};}
 const digest=sha(data),target=nativeFileV1(entry),digestFile=join(entry,"native","repo.digest");
 if(expect?.sha256!==undefined&&expect.sha256!==digest)return {action:"refused",digest,sourceDigest:null,reason:`the binary ${digest.slice(0,12)} does not match its record ${expect.sha256.slice(0,12)}`};
 if(fileShaV1(target)===digest){
  const gate=readJson(gateFileV1(entry));
  if(gate?.ok!==true||gate.sha256!==digest)writeGateV1(entry,{ok:true,sha256:digest,reason:""});
  let held;try{held=readFileSync(digestFile,"utf8").trim();}catch{held=undefined;}
  if(held===undefined||!/^[a-f0-9]{64}$/u.test(held))writeAtomic(digestFile,expect?.sourceDigest??digest);
  return {action:"current",digest,sourceDigest:hex64V1(held)&&held!==digest?held:expect?.sourceDigest??null};
 }
 const token=randomBytes(4).toString("hex"),fresh=join(dirname(target),`.repo.${token}.new`);
 try{mkdirSync(dirname(target),{recursive:true});writeFileSync(fresh,data);chmodSync(fresh,0o755);}catch(error){rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:null,reason:text(error)};}
 const {failure,digest:reported}=await selfCheckRecordV1(fresh,limits,environment);
 if(failure!==undefined){rmSync(fresh,{force:true});say(`The native binary ${digest.slice(0,12)} failed its self-check (${failure}), the installed one stays / Die native Binärdatei ${digest.slice(0,12)} hat ihren Selbsttest nicht bestanden (${failure}), die installierte bleibt`);return {action:"refused",digest,sourceDigest:null,reason:failure};}
 if(expect?.sourceDigest!=null&&reported!==null&&reported!==expect.sourceDigest){rmSync(fresh,{force:true});const reason=`the binary was built from ${reported.slice(0,12)} and not from ${expect.sourceDigest.slice(0,12)} of its record`;say(`The native binary ${digest.slice(0,12)} is refused: ${reason} / Die native Binärdatei ${digest.slice(0,12)} wird abgelehnt: ${reason}`);return {action:"refused",digest,sourceDigest:reported,reason};}
 const source=reported??expect?.sourceDigest??null;
 try{
  if(process.platform==="win32"&&existsSync(target))renameSync(target,join(dirname(target),`.repo.${token}.old`));
  renameSync(fresh,target);
  writeAtomic(digestFile,source??digest);
  writeGateV1(entry,{ok:true,sha256:digest,reason:""});
 }catch(error){rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:source,reason:text(error)};}
 for(const name of readdirSync(dirname(target)))if(name.startsWith(".repo.")&&name.endsWith(".old"))rmSync(join(dirname(target),name),{force:true});
 say(`The native binary ${digest.slice(0,12)} is staged; the daemon restarts onto it / Die native Binärdatei ${digest.slice(0,12)} ist bereitgestellt; der Daemon startet mit ihr neu`);
 return {action:"staged",digest,sourceDigest:source};
}

/** 📤️ Where an install publishes the native binary of a platform for the fleet and how often a worker looks (twin of `Publication` of `🔄️native/🧬️schema/🔣️.json`, read by `🔄️native/📤️publication/🦀️.rs`). */
export const nativePublicationV1=Object.freeze({directory:Object.freeze(["v1","native"]),record:"native.json",keep:4,maximumRecordBytes:4096,maximumRecords:32,maximumAgeMilliseconds:604_800_000,timeDigits:15,upgradeEveryMilliseconds:300_000,upgradeAfterMilliseconds:120_000,promotion:Object.freeze({file:"promoted.json",maximumBytes:2048,proofPrefix:"promotion/v1"}),takeoverDwellMilliseconds:1_800_000,takeoverQuietMilliseconds:600_000,rebaselineHoldMaximumMilliseconds:1_800_000,promotionDwellMilliseconds:1_800_000,bootstrap:Object.freeze({directory:Object.freeze(["v1","bootstrap","code"]),seal:"sealed.json",files:"files",moduleRoot:"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"}),release:Object.freeze({file:"release.json",receipt:"release-source.json",dispatcher:"repo-dispatch",dispatcherWindows:"repo-dispatch.exe",inputs:"native-inputs.json",maximumReceiptBytes:8192,maximumInputsBytes:8_388_608}),withdrawal:Object.freeze({file:"withdrawn.json",maximumBytes:2048,maximumReasonCharacters:512})});

/** 🗣️ The texts of the verb `withdraw` in both languages (twin of `WithdrawalText` of `🔄️native/🧬️schema/🔣️.json`, rendered with `{sha}`, `{target}` and `{reason}`). */
export const nativeWithdrawalTextV1=Object.freeze({withdrawn:Object.freeze({en:"The native binary {sha} of {target} is withdrawn: {reason}",de:"Die native Binärdatei {sha} von {target} ist zurückgezogen: {reason}"}),already:Object.freeze({en:"The native binary {sha} of {target} was withdrawn already",de:"Die native Binärdatei {sha} von {target} war schon zurückgezogen"}),missing:Object.freeze({en:"The store holds no published native binary {sha} of {target}",de:"Der Store enthält keine veröffentlichte native Binärdatei {sha} von {target}"}),reason:Object.freeze({en:"A withdrawal names its reason (at most 512 characters) and who withdraws",de:"Ein Zurückziehen nennt seinen Grund (höchstens 512 Zeichen) und wer zurückzieht"}),refusedPromotion:Object.freeze({en:"The native binary {sha} of {target} is withdrawn and is never promoted",de:"Die native Binärdatei {sha} von {target} ist zurückgezogen und wird nie befördert"})});

const withdrawalTextV1=(key,{sha="",target="",reason=""}={})=>["en","de"].map(language=>nativeWithdrawalTextV1[key][language].replace("{sha}",sha.slice(0,12)).replace("{target}",target).replace("{reason}",reason)).join(" / ");

const hex64V1=value=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value);

/** 🧮️ The upgrade rule (`Upgrade` of the native schema, `UpgradeCase` of its fixture; twin of `upgrade` of the Rust publication): of the promoted records of `target` that are not withdrawn and not older than the maximum age the newest wins (publication time, then sha256 ascending); the installed binary (`{sha256,mtimeMs,sourceDigest}`) is current when it has that sha256, a binary a withdrawn record names is staged over, else it is current when it has that source digest; else the baseline is the publication time of the record that names the installed sha256, else the modification time of the installed file (a binary a human copied is never replaced by an older publication); a newest record not after the baseline is current, otherwise it is staged. Resolves `{action:"none"|"current"|"stage",sha256}`. */
export function nativeUpgradeV1({records,installed,target,nowMs}){
 const own=records.filter(row=>row.target===target),held=own.filter(row=>row.promoted===true&&!row.withdrawn&&nowMs-row.publishedAtMs<=nativePublicationV1.maximumAgeMilliseconds).sort((left,right)=>right.publishedAtMs-left.publishedAtMs||(left.sha256<right.sha256?-1:left.sha256>right.sha256?1:0));
 if(held.length===0)return {action:"none",sha256:null};
 const top=held[0];
 if(installed.sha256===top.sha256)return {action:"current",sha256:null};
 if(own.some(row=>row.withdrawn&&row.sha256===installed.sha256))return {action:"stage",sha256:top.sha256};
 if(top.sourceDigest!==null&&installed.sourceDigest===top.sourceDigest){
  const own=records.find(row=>row.target===target&&row.sha256===installed.sha256);
  return own!==undefined&&own.publisher===top.publisher&&own.sourceDigest===top.sourceDigest&&top.publishedAtMs>own.publishedAtMs?{action:"stage",sha256:top.sha256}:{action:"current",sha256:null};
 }
 const named=own.find(row=>row.sha256===installed.sha256),baseline=named?.publishedAtMs??installed.mtimeMs??0;
 return top.publishedAtMs<=baseline?{action:"current",sha256:null}:{action:"stage",sha256:top.sha256};
}

/** 📖️ The records of `target` in the store, newest first; a directory without a readable, oversized or malformed record is skipped, never trusted. */
/** 🏷️ The proof of a promotion marker (`Promotion` of the native schema, twin of `promotion_proof`): sha256 of the UTF-8 text of the proof prefix, target, sha256, source digest (empty when null), flight and promotion time joined by NUL.
 * @see ../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `proof` */
export const nativePromotionProofV1=({target,sha256,sourceDigest,flight,promotedAtMs})=>sha(Buffer.from([nativePublicationV1.promotion.proofPrefix,target,sha256,sourceDigest??"",flight,String(promotedAtMs)].join("\0")));

/** 🏅️ Whether `marker` promotes `record` (twin of `promotion_holds`): exactly the members of `Promotion`, version 1, the target, sha256 and source digest of the record, and the proof of its fields.
 * @see ../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `promotion` */
export function nativePromotionHoldsV1(record,marker){
 if(marker===null||typeof marker!=="object"||Array.isArray(marker))return false;
 const members=["version","target","sha256","sourceDigest","flight","promotedAtMs","proof"];
 if(Object.keys(marker).length!==members.length||!members.every(name=>Object.hasOwn(marker,name)))return false;
 if(marker.version!==1||typeof marker.flight!=="string"||marker.flight===""||marker.flight.length>128||!Number.isInteger(marker.promotedAtMs)||marker.promotedAtMs<1)return false;
 if(marker.target!==record.target||marker.sha256!==record.sha256||marker.sourceDigest!==record.sourceDigest||!hex64V1(marker.proof))return false;
 return marker.proof===nativePromotionProofV1(marker);
}

const nativeMarkerLimitV1=kind=>nativePublicationV1[kind].maximumBytes??nativePublicationV1.maximumRecordBytes;
const nativeMarkerOfV1=(directory,kind="promotion")=>{try{const file=join(directory,nativePublicationV1[kind].file);return statSync(file).size>nativeMarkerLimitV1(kind)?null:JSON.parse(readFileSync(file,"utf8"));}catch{return null;}};

/** 🚮️ Whether `marker` withdraws `record` (`Withdrawal` of the native schema, twin of `withdrawal_holds`): exactly its members, version 1, a reason of 1 to `maximumReasonCharacters` characters, who withdrew it, its time, and the target and sha256 of the record.
 * @see ../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `withdrawal` */
export function nativeWithdrawalHoldsV1(record,marker){
 if(marker===null||typeof marker!=="object"||Array.isArray(marker))return false;
 const members=["version","target","sha256","reason","by","withdrawnAtMs"];
 if(Object.keys(marker).length!==members.length||!members.every(name=>Object.hasOwn(marker,name))||marker.version!==1)return false;
 if(typeof marker.reason!=="string"||marker.reason===""||[...marker.reason].length>nativePublicationV1.withdrawal.maximumReasonCharacters||typeof marker.by!=="string"||marker.by===""||marker.by.length>128||!Number.isInteger(marker.withdrawnAtMs)||marker.withdrawnAtMs<1)return false;
 return typeof marker.target==="string"&&/^[a-z0-9]+-[a-z0-9_]+$/u.test(marker.target)&&marker.target===record.target&&marker.sha256===record.sha256;
}

const markedRowV1=(row,directory,promotion,withdrawal,release)=>{const withdrawn=nativeWithdrawalHoldsV1(row,withdrawal)?withdrawal.reason:null;return {...row,directory,release:nativeReleaseOfV1(release),withdrawn,promoted:withdrawn===null&&nativePromotionHoldsV1(row,promotion)};};

/** ✂️ The records a publication keeps (`Prune` of the native schema, `PruneCase` of its fixture, twin of `kept`): the newest `keep` (publication time, then sha256 ascending) and the newest promoted record that is not withdrawn, newest first. */
export function nativeKeptV1(rows,keep=nativePublicationV1.keep){
 const ordered=[...rows].sort(newestFirstV1),stay=ordered.slice(0,keep),promoted=ordered.find(row=>row.promoted===true&&!row.withdrawn);
 return promoted===undefined||stay.includes(promoted)?stay:[...stay,promoted];
}

/** 🚮️ The verb `withdraw` (twin of `withdraw` of the Rust publication): writes the marker `withdrawn.json` of the record `sha256` of `target` with the reason and who withdraws by a rename, so the record is never promoted, staged, adopted or kept as the promoted one. Resolves `{withdrawn,already,target,sha256}`; throws in both languages for a missing reason or record.
 * @see ../🔄️native/🧬️schema/🔣️.json `Withdrawal` */
export function withdrawNativeV1(store,{target=targetV1(),sha256,reason,by,nowMs=Date.now()}){
 if(typeof reason!=="string"||reason.trim()===""||[...reason].length>nativePublicationV1.withdrawal.maximumReasonCharacters||typeof by!=="string"||by===""||by.length>128)throw Error(withdrawalTextV1("reason"));
 const row=hex64V1(sha256)?nativeRecordsV1(store,target).find(item=>item.sha256===sha256):undefined;
 if(row===undefined)throw Error(withdrawalTextV1("missing",{sha:String(sha256??""),target}));
 if(row.withdrawn!==null)return {withdrawn:false,already:true,target,sha256};
 const file=join(row.directory,nativePublicationV1.withdrawal.file),part=`${file}.${process.pid}.tmp`;
 try{writeFileSync(part,`${JSON.stringify({version:1,target,sha256,reason,by,withdrawnAtMs:nowMs})}\n`);renameSync(part,file);}catch(error){rmSync(part,{force:true});throw error;}
 return {withdrawn:true,already:false,target,sha256};
}

const promotionMarkerV1=(row,flight,nowMs)=>{
 const marker={version:1,target:row.target,sha256:row.sha256,sourceDigest:row.sourceDigest,flight,promotedAtMs:nowMs,proof:""};
 marker.proof=nativePromotionProofV1(marker);
 return marker;
};

/** 🚀️ The promotion of a fleet without a person (`Verification` of the native schema): the running daemon that was started from the binary `launched` writes the marker of its record by a rename when `nativePromotionDueV1` says so, so the store upgrade path no longer waits for a verb that nothing calls. Every read and write of the store is asynchronous and ends after `milliseconds`. Resolves to whether a marker was written; a record that holds one stays.
 * @see ../../🔄️native/🧬️schema/🔣️.json `Verification` */
export async function promoteVerifiedNativeV1(store,{launched,uptimeMs,rebaselineAgeMs,healthy,flight,milliseconds,nowMs=Date.now(),policy=nativePublicationV1}){
 if(typeof launched!=="string")return false;
 const row=(await nativeRecordsBoundedV1(store,targetV1(),milliseconds)).find(item=>item.sha256===launched);
 if(row===undefined||row.withdrawn!==null||!nativePromotionDueV1({uptimeMs,running:launched,sha256:row.sha256,healthy,promoted:row.promoted,rebaselineAgeMs},{...nativePublicationV1,...policy}))return false;
 const file=join(row.directory,nativePublicationV1.promotion.file),part=`${file}.${process.pid}.tmp`;
 try{await timed(fs.writeFile(part,`${JSON.stringify(promotionMarkerV1(row,flight,nowMs))}\n`),milliseconds);await timed(fs.rename(part,file),milliseconds);}catch(error){await fs.rm(part,{force:true}).catch(()=>{});throw error;}
 return true;
}

/** 🚀️ The one verb of a landed flight: promotes the published native binary `sha256` (default the newest record) of `target` by writing its marker `promoted.json` into the record directory by a rename; a record that already holds a marker stays. Throws for an empty flight or a record the store does not hold.
 * @see ../🔄️native/📤️publication/🦀️.rs `promote` */
export function promoteNativeV1(store,{target=targetV1(),sha256,flight,nowMs=Date.now()}){
 if(typeof flight!=="string"||flight===""||flight.length>128)throw Error("a promotion names its flight");
 const held=nativeRecordsV1(store,target),row=sha256===undefined?held[0]:held.find(item=>item.sha256===sha256);
 if(row===undefined)throw Error(`no published native binary${sha256===undefined?"":` ${sha256.slice(0,12)}`} of ${target}`);
 if(row.withdrawn!==null)throw Error(withdrawalTextV1("refusedPromotion",{sha:row.sha256,target}));
 if(row.promoted)return {promoted:false,already:true,target,sha256:row.sha256};
 const file=join(row.directory,nativePublicationV1.promotion.file),part=`${file}.${process.pid}.tmp`;
 try{writeFileSync(part,`${JSON.stringify(promotionMarkerV1(row,flight,nowMs))}\n`);renameSync(part,file);}catch(error){rmSync(part,{force:true});throw error;}
 return {promoted:true,already:false,target,sha256:row.sha256};
}

export function nativeRecordsV1(store,target){
 const policy=nativePublicationV1,base=join(store,...policy.directory,target),found=[];
 let names;try{names=readdirSync(base).filter(name=>!name.startsWith(".")).sort().reverse().slice(0,policy.maximumRecords);}catch{return found;}
 for(const name of names)try{
  const file=join(base,name,policy.record);
  if(statSync(file).size>policy.maximumRecordBytes)continue;
  const row=JSON.parse(readFileSync(file,"utf8"));
  if(nativeRecordValidV1(row,target))found.push(markedRowV1(row,join(base,name),nativeMarkerOfV1(join(base,name)),nativeMarkerOfV1(join(base,name),"withdrawal"),nativeMarkerOfV1(join(base,name),"release")));
 }catch{}
 return found.sort(newestFirstV1);
}

const nativeRecordValidV1=(row,target)=>row?.version===1&&row.target===target&&hex64V1(row.sha256)&&Number.isInteger(row.bytes)&&row.bytes>0&&(row.sourceDigest===null||hex64V1(row.sourceDigest))&&(row.generation===null||hex64V1(row.generation))&&Number.isInteger(row.publishedAtMs)&&row.publishedAtMs>0&&typeof row.publisher==="string"&&row.publisher!=="";
/** 📎️ The release members `release.json` of a record directory names (`RecordRelease` of the native schema, twin of `release_of`), `null` without one or for one that is not exactly of the shape. */
const nativeReleaseOfV1=value=>{const members=["version","receipt","dispatcher","inputs"];return value!==null&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).length===members.length&&members.every(name=>Object.hasOwn(value,name))&&value.version===1&&hex64V1(value.receipt)&&(value.dispatcher===null||hex64V1(value.dispatcher))&&hex64V1(value.inputs)?{receipt:value.receipt,dispatcher:value.dispatcher,inputs:value.inputs}:null;};
const newestFirstV1=(left,right)=>right.publishedAtMs-left.publishedAtMs||(left.sha256<right.sha256?-1:1);

/** 📖️ The records of `target` read without ever blocking the event loop (twin of `nativeRecordsV1` for the boot, which must stay alive while the store does not answer): every read of the store is asynchronous and ends after `milliseconds`; a record that does not answer in time is skipped like a malformed one. */
export async function nativeRecordsBoundedV1(store,target,milliseconds){
 const policy=nativePublicationV1,base=join(store,...policy.directory,target);
 let names;try{names=(await timed(fs.readdir(base),milliseconds)).filter(name=>!name.startsWith(".")).sort().reverse().slice(0,policy.maximumRecords);}catch{return [];}
 const rows=await Promise.all(names.map(async name=>{
  try{
   const file=join(base,name,policy.record);
   if((await timed(fs.stat(file),milliseconds)).size>policy.maximumRecordBytes)return undefined;
   const row=JSON.parse(await timed(fs.readFile(file,"utf8"),milliseconds));
   if(!nativeRecordValidV1(row,target))return undefined;
   const marker=async kind=>{try{const markerFile=join(base,name,policy[kind].file);if((await timed(fs.stat(markerFile),milliseconds)).size<=nativeMarkerLimitV1(kind))return JSON.parse(await timed(fs.readFile(markerFile,"utf8"),milliseconds));}catch{}return null;};
   return markedRowV1(row,join(base,name),await marker("promotion"),await marker("withdrawal"),await marker("release"));
  }catch{return undefined;}
 }));
 return rows.filter(row=>row!==undefined).sort(newestFirstV1);
}

/** 📤️ Publishes the entry of the shipped updaters for one record (twin of `publish_bootstrap` of the Rust publication, `Publication.bootstrap` of the native schema): a sealed code snapshot `<store>/v1/bootstrap/code/<source digest>` whose only file is the binary under its snapshot name (`bin/repo-<target>`), linked to the payload of the record (copied where the volume cannot link), built in a private directory, sealed last, renamed into place and read back (the seal is closed and the bytes have the sha256 of the record). A record without a source digest writes none; an intact entry stays. Resolves to whether an entry was written. */
export function publishBootstrapV1(store,row){
 const policy=nativePublicationV1.bootstrap;
 if(row.sourceDigest===null)return false;
 const windows=row.target.startsWith("win32"),name=`bin/repo-${row.target}${windows?".exe":""}`,base=join(store,...policy.directory),entry=join(base,row.sourceDigest),payload=join(row.directory,windows?"repo.exe":"repo");
 const intact=directory=>{
  try{
   const seal=JSON.parse(readFileSync(join(directory,policy.seal),"utf8")),file=seal.files?.[0];
   if(seal.version!==1||seal.digest!==row.sourceDigest||seal.files.length!==1||file.path!==name||file.sha256!==row.sha256)return false;
   const data=readFileSync(join(directory,policy.files,...name.split("/")));
   return data.length===file.bytes&&sha(data)===file.sha256;
  }catch{return false;}
 };
 if(intact(entry))return false;
 const sealed=(()=>{try{const seal=JSON.parse(readFileSync(join(entry,policy.seal),"utf8"));return seal.version===1&&seal.digest===row.sourceDigest&&Array.isArray(seal.files)&&seal.files.length>0&&seal.files.every(file=>{const data=readFileSync(join(entry,policy.files,...file.path.split("/")));return data.length===file.bytes&&sha(data)===file.sha256;});}catch{return false;}})();
 if(sealed)throw Error(`the entry ${row.sourceDigest.slice(0,12)} is sealed with other content and is never overwritten; its sources changed without their digest / der Eintrag ${row.sourceDigest.slice(0,12)} ist mit anderem Inhalt versiegelt und wird nie überschrieben; seine Quellen haben sich ohne ihren Digest geändert`);
 const token=`${process.pid}-${randomBytes(4).toString("hex")}`,temporary=join(base,`.tmp-native-${token}`),file=join(temporary,policy.files,...name.split("/"));
 try{
  mkdirSync(dirname(file),{recursive:true});
  try{linkSync(payload,file);}catch{copyFileSync(payload,file);}
  chmodSync(file,0o755);
  const data=readFileSync(file);
  if(sha(data)!==row.sha256)throw Error("the payload differs from its record");
  writeFileSync(join(temporary,policy.seal),JSON.stringify({version:1,digest:row.sourceDigest,createdMs:row.publishedAtMs,moduleRoot:policy.moduleRoot,files:[{path:name,bytes:data.length,sha256:row.sha256,executable:!windows}]}));
  const aside=join(base,`.tmp-native-${token}-old`);
  try{renameSync(entry,aside);}catch{}
  try{renameSync(temporary,entry);}finally{rmSync(aside,{recursive:true,force:true});}
 }catch(error){rmSync(temporary,{recursive:true,force:true});if(intact(entry))return false;throw error;}
 if(!intact(entry))throw Error("the entry fails its check after it was written");
 return true;
}

/** 🛡️ The source digests that the records of every target (`target` when given) name, newest first per target: the code pruning of the store keeps the entries of exactly these digests, so the one the shipped updaters read never goes while a record offers it (twin of `source_digests`). */
export function nativeSourceDigestsV1(store,target){
 const base=join(store,...nativePublicationV1.directory);let targets;
 try{targets=target===undefined?readdirSync(base).filter(name=>!name.startsWith(".")).sort():[target];}catch{return [];}
 return targets.flatMap(name=>nativeRecordsV1(store,name).flatMap(row=>row.sourceDigest===null?[]:[row.sourceDigest]));
}

/** 📤️ Publishes `file` as the native binary of `target` (twin of `publish` of the Rust publication): a directory with the record, the binary and, when `release` names them (`{receipt,dispatcher,inputs}` paths), the members of its release under their `Publication.release` names with `release.json` naming each by its sha256, appears under its final name in one rename, so a reader never sees half of it; a binary the store already holds changes nothing; every record that `nativeKeptV1` does not keep is removed. The entry of the shipped updaters (`publishBootstrapV1`) is written after the record, also for a record that exists already (a store published before this layout gains it). Resolves to whether a record was written. */
export function publishNativeV1(store,file,{target=targetV1(),sourceDigest=null,generation=null,publisher,nowMs=Date.now(),release=undefined}){
 const policy=nativePublicationV1,data=readFileSync(file),digest=sha(data),windows=target.startsWith("win32");
 const members=release===undefined?[]:[[policy.release.receipt,release.receipt,policy.release.maximumReceiptBytes],[policy.release.inputs,release.inputs,policy.release.maximumInputsBytes],...release.dispatcher===undefined?[]:[[windows?policy.release.dispatcherWindows:policy.release.dispatcher,release.dispatcher,Number.MAX_SAFE_INTEGER]]].map(([name,path,limit])=>{const bytes=readFileSync(path);if(bytes.length===0||bytes.length>limit)throw Error(`the release member ${name} is empty or larger than ${limit} bytes / der Release-Teil ${name} ist leer oder größer als ${limit} Bytes`);return {name,bytes,digest:sha(bytes)};});
 const releaseRecord=release===undefined?undefined:{version:1,receipt:members[0].digest,dispatcher:members[2]?.digest??null,inputs:members[1].digest};
 if(data.length===0)throw Error("the binary is empty");
 const known=nativeRecordsV1(store,target).find(row=>row.sha256===digest);
 if(known!==undefined){try{publishBootstrapV1(store,known);}catch(error){throw Error(`bootstrap entry: ${text(error)}`);}return false;}
 const named=sourceDigest===null?undefined:nativeRecordsV1(store,target).find(row=>row.sourceDigest===sourceDigest);
 if(named!==undefined)throw Error(`the source digest ${sourceDigest.slice(0,12)} already names the binary ${named.sha256.slice(0,12)} of ${target} published by ${named.publisher}, not ${digest.slice(0,12)}; the sources changed without their digest, build again / der Quellen-Digest ${sourceDigest.slice(0,12)} benennt schon die Binärdatei ${named.sha256.slice(0,12)} von ${target}, veröffentlicht von ${named.publisher}, nicht ${digest.slice(0,12)}; die Quellen haben sich ohne ihren Digest geändert, neu bauen`);
 const base=join(store,...policy.directory,target),name=`${String(nowMs).padStart(policy.timeDigits,"0")}-${digest.slice(0,16)}`,temporary=join(base,`.${name}.${process.pid}.tmp`),binary=process.platform==="win32"?"repo.exe":"repo";
 mkdirSync(base,{recursive:true});rmSync(temporary,{recursive:true,force:true});
 try{
  mkdirSync(temporary);writeFileSync(join(temporary,binary),data);chmodSync(join(temporary,binary),0o755);
  for(const member of members){writeFileSync(join(temporary,member.name),member.bytes);if(member.name!==policy.release.receipt&&member.name!==policy.release.inputs)chmodSync(join(temporary,member.name),0o755);}
  if(releaseRecord!==undefined)writeFileSync(join(temporary,policy.release.file),`${JSON.stringify(releaseRecord)}\n`);
  writeFileSync(join(temporary,policy.record),`${JSON.stringify({version:1,target,sha256:digest,bytes:data.length,sourceDigest,generation,publishedAtMs:nowMs,publisher})}\n`);
  renameSync(temporary,join(base,name));
 }catch(error){rmSync(temporary,{recursive:true,force:true});throw error;}
 const held=nativeRecordsV1(store,target),stay=nativeKeptV1(held,policy.keep);
 for(const old of held)if(!stay.includes(old))rmSync(old.directory,{recursive:true,force:true});
 const fresh=stay.find(row=>row.sha256===digest);
 if(fresh!==undefined)try{publishBootstrapV1(store,fresh);}catch(error){throw Error(`bootstrap entry: ${text(error)}`);}
 return true;
}

/** 🛰️ The upgrade of one machine (twin of `upgrade_from_store`): applies the rule to the records of this platform and stages the newest binary behind its record (size and sha256 of the payload, self-check, source digest). Resolves to `{action:"none"|"current"|"staged"|"refused",digest,reason?}`. */
export async function upgradeNativeFromStoreV1(entry,store,environment,limits,say=()=>{},nowMs=Date.now(),hold=undefined){
 const target=targetV1(),file=nativeFileV1(entry),records=await nativeRecordsBoundedV1(store,target,limits.storeMs);
 let held;try{held=readFileSync(join(entry,"native","repo.digest"),"utf8").trim();}catch{held=undefined;}
 let mtimeMs=null;try{mtimeMs=Math.floor(statSync(file).mtimeMs);}catch{}
 const installed={sha256:fileShaV1(file)??null,mtimeMs,sourceDigest:hex64V1(held)?held:null},verdict=nativeUpgradeV1({records,installed,target,nowMs});
 if(verdict.action!=="stage")return {action:verdict.action,digest:null};
 const top=records.find(item=>item.sha256===verdict.sha256),reason=hold===undefined?null:nativeUpgradeHoldV1({uptimeMs:hold.uptimeMs,topPublishedAtMs:top.publishedAtMs,rebaselineAgeMs:hold.rebaselineAgeMs,nowMs},hold.policy??nativePublicationV1);
 if(reason!==null)return {action:"held",digest:null,reason};
 const row=records.find(item=>item.sha256===verdict.sha256),payload=join(row.directory,process.platform==="win32"?"repo.exe":"repo");
 let data;try{data=await timed(fs.readFile(payload),limits.gateMs);}catch(error){return {action:"refused",digest:verdict.sha256,reason:`the published binary cannot be read: ${text(error)}`};}
 if(data.length!==row.bytes||sha(data)!==row.sha256)return {action:"refused",digest:verdict.sha256,reason:`the published binary ${verdict.sha256.slice(0,12)} does not match its record`};
 return stageNativeV1(entry,payload,environment,limits,say,{sha256:row.sha256,sourceDigest:row.sourceDigest,data});
}

/** 🔏️ The digest of the native sources a binary reports in its self-check (`null` for a build that embeds none), `undefined` when the binary fails its self-check. Used by an install before it publishes the binary: a binary that does not pass is never offered to the fleet. */
export async function nativeSelfCheckV1(file,environment,limits){const {failure,digest}=await selfCheckRecordV1(file,limits,environment);return failure===undefined?{ok:true,digest}:{ok:false,digest:null,reason:failure};}

/** 🛒️ The native binary offered by the store for this platform: the intact sealed snapshot of the most attested code that holds `bin/repo-<target>`. */
async function offeredNativeV1(entry,store,limits){
 const name=`bin/repo-${targetV1()}${process.platform==="win32"?".exe":""}`;
 for(const offer of await storeOffers(store,entry,limits,Date.now()))try{
  const seal=JSON.parse(await timed(fs.readFile(join(offer.directory,"sealed.json"),"utf8"),limits.storeMs)),file=seal.files?.find(item=>item.path===name);
  if(file===undefined)continue;
  const data=await timed(fs.readFile(join(offer.directory,"files",...name.split("/"))),limits.storeMs);
  if(data.length===file.bytes&&sha(data)===file.sha256)return {digest:offer.digest,data};
 }catch{}
 return undefined;
}

/** 🔒️ Whether the native binary of this machine may be replaced by a newer published one: an installed binary and an engine word `auto`, or `rust` while no binary is pinned by `SEMIO_FLEET_REPO`; never `script`. */
/** ✋️ Where the declared holds of the fleet live below a checkout. */
export const NATIVE_HOLDS_FILE_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json";
const holdOrigin=/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;
const holdsOfV1=text=>{try{if(Buffer.byteLength(text)>65536)return null;const value=JSON.parse(text);if(value===null||typeof value!=="object"||Object.keys(value).some(key=>key!=="$schema"&&key!=="version"&&key!=="holds")||value.version!==1||value.holds===null||typeof value.holds!=="object"||Array.isArray(value.holds))return null;for(const [name,hold] of Object.entries(value.holds)){if(!["self-reinstall","fleet-host","worker-status","native"].includes(name)||hold===null||typeof hold!=="object"||Object.keys(hold).sort().join(" ")!=="reason released"||!["daemon-freeze","grant"].includes(hold.reason)||!Array.isArray(hold.released)||hold.released.length>512||new Set(hold.released).size!==hold.released.length||hold.released.some(origin=>typeof origin!=="string"||!holdOrigin.test(origin)))return null;}return value.holds;}catch{return null;}};
/** ⚖️ Whether an action is held on this machine, decided like the build holds (`holdVerdict` rows of `✋️holds`): `machine` and `file` are the texts of `machine.json` and the hold file, `null` when there is none. */
export function holdVerdictV1(name,explicit,machine,file){
 if(explicit)return {held:false,code:"explicit"};
 if(machine===null)return {held:false,code:"not-fleet"};
 if(file===null)return {held:true,code:"file-missing"};
 const holds=holdsOfV1(file);if(holds===null)return {held:true,code:"file-invalid"};
 const hold=holds[name];if(hold===undefined)return {held:false,code:"not-declared"};
 let origin;try{origin=JSON.parse(machine)?.originId;}catch{}
 if(typeof origin!=="string"||!holdOrigin.test(origin))return {held:true,code:"origin-unknown"};
 return hold.released.includes(origin)?{held:false,code:"released"}:{held:true,code:"held"};
}
/** 🛑️ Whether the `native` hold of the checkout at `worktree` stops this machine from promoting or adopting a published binary by itself. */
export function nativeReleaseHeldV1(worktree){
 const read=path=>{try{return readFileSync(path,"utf8");}catch(error){return error?.code==="ENOENT"?null:"";}};
 return holdVerdictV1("native",false,read(join(worktree,".cache","f","machine.json")),read(join(worktree,NATIVE_HOLDS_FILE_V1))).held;
}

export const nativeUpgradeAllowedV1=(entry,environment)=>{const word=engineWordV1(entry);return word!=="script"&&!(word==="rust"&&environment.SEMIO_FLEET_REPO!==undefined)&&fileShaV1(nativeFileV1(entry))!==undefined;};

/** 🔄️ The upgrade a boot cycle gives an installed native binary before it starts the daemon: the newest binary the store publishes for this platform replaces it when the rule says so (`upgradeNativeFromStoreV1`), so a machine whose own daemon cannot upgrade (an old binary without the duty, a stalled supervision) is still brought forward by a directed restart. Only for the `auto` and the `rust` engine (the latter unless `SEMIO_FLEET_REPO` pins a binary) and an installed binary; `script` and `rust` are the choice of the machine. Never throws. Resolves to the action. */
export async function adoptNativeV1(entry,store,environment,limits,say=()=>{}){
 if(store===undefined||!nativeUpgradeAllowedV1(entry,environment))return "none";
 try{return (await upgradeNativeFromStoreV1(entry,store,environment,limits,say)).action;}catch{return "refused";}
}

/** 🩺️ The health gate of the native daemon: makes sure `native/repo` exists (fetched from the store when it is missing) and holds a self-check pass for exactly this binary in `native/gate.json`. A failed pass is not repeated for the same binary before `gateRetryMs`. Resolves to whether the native daemon may run. */
export async function gateNativeV1(entry,store,environment,limits,say=()=>{}){
 const file=nativeFileV1(entry),gate=readJson(gateFileV1(entry)),now=Date.now();
 let present=fileShaV1(file);
 if(present===undefined){
  if(gate?.ok===false&&gate.sha256===null&&now-gate.atMs<limits.gateRetryMs)return false;
  if(store!==undefined&&(await upgradeNativeFromStoreV1(entry,store,environment,limits,say)).action==="staged")return true;
  const found=store===undefined?undefined:await offeredNativeV1(entry,store,limits);
  if(found===undefined){writeGateV1(entry,{ok:false,sha256:null,reason:"the store offers no native binary"});return false;}
  const part=`${file}.${randomBytes(4).toString("hex")}.part`;
  try{mkdirSync(dirname(file),{recursive:true});writeFileSync(part,found.data);chmodSync(part,0o755);}catch(error){rmSync(part,{force:true});writeGateV1(entry,{ok:false,sha256:null,reason:text(error)});return false;}
  const failure=await selfCheckV1(part,limits,environment);
  if(failure!==undefined){rmSync(part,{force:true});writeGateV1(entry,{ok:false,sha256:sha(found.data),reason:failure});say(`The native binary ${found.digest.slice(0,12)} of the store failed its self-check (${failure}) / Die native Binärdatei ${found.digest.slice(0,12)} des Stores hat ihren Selbsttest nicht bestanden (${failure})`);return false;}
  try{renameSync(part,file);writeAtomic(join(entry,"native","repo.digest"),found.digest);}catch(error){rmSync(part,{force:true});writeGateV1(entry,{ok:false,sha256:null,reason:text(error)});return false;}
  writeGateV1(entry,{ok:true,sha256:sha(found.data),reason:""});
  say(`The native binary ${found.digest.slice(0,12)} was fetched from the store and passed its self-check / Die native Binärdatei ${found.digest.slice(0,12)} wurde aus dem Store geholt und hat ihren Selbsttest bestanden`);
  return true;
 }
 if(gate?.sha256===present&&(gate.ok===true||now-gate.atMs<limits.gateRetryMs))return gate.ok===true;
 const failure=await selfCheckV1(file,limits,environment);
 writeGateV1(entry,{ok:failure===undefined,sha256:present,reason:failure??""});
 if(failure!==undefined)say(`The native binary failed its self-check (${failure}), the script daemon runs / Die native Binärdatei hat ihren Selbsttest nicht bestanden (${failure}), der Skript-Daemon läuft`);
 return failure===undefined;
}

/** 🩺️ Why the daemon child of the supervisor did not start, written by it to `.cache/f/boot/start-failure.json` (the self-check or import error of the code on disk): appended to the bare exit reason when it is newer than `sinceMs`, so a start failure right after a lift names the module or JSON that did not load instead of `exit 70`. */
export const startFailureV1=(root,sinceMs,reason)=>{const found=readJson(join(root,".cache","f","boot","start-failure.json"));return typeof found?.reason==="string"&&found.reason!==""&&Number(found.atMs)>=sinceMs?`${reason}: ${found.reason}`.slice(0,1500):reason;};

/** 🗒️ Wraps the sink of the notices of the boot stage so that its last `keep` lines, each with its time and at most 600 characters, are also kept in `<entry>/notes.txt` (on the closed list of the gate verb `log`): what the stage decided between two attempts (which code it tried, why none ran, what it put in place) is otherwise only in a service log that Linux and Windows machines do not serve through the gate. Never throws.
 * @see ../🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json `Policy.log` */
export function notesV1(entry,say,keep=60,now=Date.now){
 const lines=[];
 return line=>{
  try{say?.(line);}finally{
   try{lines.push(`${new Date(now()).toISOString()} ${String(line).replace(/\s+/gu," ").slice(0,600)}`);if(lines.length>keep)lines.splice(0,lines.length-keep);writeAtomic(join(entry,"notes.txt"),`${lines.join("\n")}\n`);}catch{}
  }
 };
}

/** 📜️ The attempts of the boot stage as plain lines, newest last: per attempt its time, source, digest and outcome, then the last lines the code printed. `<entry>/attempts.txt` is on the closed list of the gate verb `log`, so a machine whose start ends in a loop tells why without a person on it (the service log of Linux and Windows is not readable through the gate).
 * @see ../🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json `Policy.log` */
export function attemptsTextV1(attempts,keep=6,lines=8){
 return attempts.slice(-keep).flatMap(row=>[`${new Date(Number(row.atMs)||0).toISOString()} ${row.source??"-"} ${String(row.digest??"-").slice(0,12)} ${String(row.outcome??"")}`.slice(0,400),...(Array.isArray(row.tail)?row.tail.slice(-lines).map(line=>`  ${String(line).slice(0,400)}`):[])]).join("\n")+"\n";
}

function stateOf(entry,startedMs){
 let value={version:1,pid:process.pid,startedMs,bootVersion:bootVersionV1,phase:"starting",source:null,digest:null,base:null,reason:"",attempts:[],nextMs:null,step:null,stepSinceMs:null,child:null,wallMs:Date.now()};
 const write=()=>{try{writeAtomic(join(entry,"state.json"),JSON.stringify(value));}catch{}};
 return {get:()=>value,set:patch=>{value={...value,...patch,wallMs:Date.now()};write();},attempt:record=>{value={...value,attempts:[...value.attempts,{...record,atMs:Date.now()}].slice(-8),wallMs:Date.now()};write();try{writeAtomic(join(entry,"attempts.txt"),attemptsTextV1(value.attempts));}catch{}}};
}

/** 🩹️ Whether a start failure says that the worktree lacks files its code imports (a module or file that is not there) and not that its code is wrong: an incomplete worktree, which no code of the worktree can heal because it is the replica that fills it and the replica needs running code first. A syntax error, a missing export or a thrown error is code in flux and stays a failure of the code. Pure. */
export function incompleteWorktreeV1(why){return /Cannot find module|Cannot find package|ERR_MODULE_NOT_FOUND|Module not found|ENOENT: no such file/iu.test(String(why??""));}

/** 💧️ Puts the files of an intact sealed code that the worktree lacks into the worktree, never replacing or touching a file that is there (a link, even a broken one, counts as there), each verified by its sha256 and written atomically; stops at `deadlineMs` and answers what it did, so a later call goes on where this one stopped. Pure but for the files.
 * @see ../🧬️schema/🔣️.json `Hydration` */
export function hydrateWorktreeV1({root,directory,deadlineMs=Infinity,now=Date.now}){
 const seal=readJson(join(directory,"sealed.json"));
 if(!Array.isArray(seal?.files))return {created:0,present:0,refused:0,partial:false};
 let created=0,present=0,refused=0,partial=false;
 for(const file of seal.files){
  const parts=typeof file.path==="string"?file.path.split("/"):[];
  if(parts.length===0||parts.some(part=>part===""||part===".."||part===".git"||part===".cache")){refused++;continue;}
  const destination=join(root,...parts);
  try{lstatSync(destination);present++;continue;}catch{}
  if(now()>=deadlineMs){partial=true;break;}
  try{
   const data=readFileSync(join(directory,"files",...parts));
   if(sha(data)!==file.sha256){refused++;continue;}
   mkdirSync(dirname(destination),{recursive:true});
   const temporary=`${destination}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
   try{writeFileSync(temporary,data,file.executable===true?{mode:0o755}:undefined);renameSync(temporary,destination);}catch(error){rmSync(temporary,{force:true});throw error;}
   created++;
  }catch{refused++;}
 }
 return {created,present,refused,partial};
}

/** 💧️ Heals an incomplete worktree from the first intact sealed code the ladder would run (green store code or local seal at or above the pinned floor): the receive-only marker is written first (the replica then publishes nothing until it compared every file with the mesh head, and keeps a file that differs from the head under `lost/` and restores the head), then the missing files are filled in, so the code of the worktree starts again by itself and the replica can catch up without the operator's `rebaseline`. Never throws; answers what `hydrateWorktreeV1` answers.
 * @see ../../🎣️tiers/🟦️.ts `REBASELINE_POLICY_V1` */
async function hydrateIncompleteV1({root,entry,store,floor,sealedLocals,limits,say,now}){
 const offers=store===undefined?[]:(await storeOffers(store,entry,limits,now())).filter(offer=>aboveFloorV1(offer.createdMs,floor));
 for(const step of codeSourcePlanV1(sealedLocals,offers)){
  const directory=step.source==="store"?await fetchOffer(entry,offers.find(offer=>offer.digest===step.digest),limits,donorDirectoriesV1(root,entry)):sealedLocals.find(item=>item.digest===step.digest)?.directory;
  if(directory===undefined||intact(directory)===undefined)continue;
  try{if(!existsSync(rebaselineFile(root)))writeAtomic(rebaselineFile(root),JSON.stringify({version:1,sequence:0,atMs:Date.now(),by:"boot-hydrate",reason:"incomplete-worktree"}));}catch{return {created:0,present:0,refused:0,partial:false};}
  const result=hydrateWorktreeV1({root,directory,deadlineMs:Date.now()+Math.floor(limits.stepMs*0.8)});
  say(`The worktree lacked ${result.created} files of the sealed code ${step.digest.slice(0,12)}; they were put in place and the replica receives only until it caught up${result.partial?" (more follow in the next round)":""}${result.refused>0?`, ${result.refused} refused`:""} / Dem Arbeitsverzeichnis fehlten ${result.created} Dateien des versiegelten Codes ${step.digest.slice(0,12)}; sie wurden eingesetzt und die Replika empfängt nur, bis sie aufgeholt hat${result.partial?" (weitere folgen in der nächsten Runde)":""}${result.refused>0?`, ${result.refused} abgelehnt`:""}`);
  return result;
 }
 return {created:0,present:0,refused:0,partial:false};
}

async function cycle(context){
 const {entry,root,moduleRel,limits,signal,say,state}=context,module=join(root,...moduleRel.split("/")),now=()=>Date.now();
 if(!existsSync(root)){state.set({phase:"waiting",source:null,digest:null,base:null,reason:`the worktree ${root} does not exist`});say(`The worktree ${root} does not exist, waiting / Das Arbeitsverzeichnis ${root} existiert nicht, es wird gewartet`);return {kind:"none"};}
 let rejected=false,why="";
 const run=async(spec)=>{
  state.set({phase:"starting",source:spec.source,digest:spec.digest??null,base:spec.base,reason:spec.reason,finding:spec.finding??null});
  let goodTimer;
  if(spec.source==="worktree"&&spec.native===undefined&&limits.lastGoodMs>0&&spec.script!==undefined)try{
   const started=closureDigestV1(closureOfV1(root,moduleRel,spec.script));
   goodTimer=setTimeout(()=>{try{keepLastGoodV1(entry,root,moduleRel,spec.script,started);}catch{}},limits.lastGoodMs);goodTimer.unref?.();
  }catch{}
  const outcome=await launch(spec,context);clearTimeout(goodTimer);
  state.attempt({source:spec.source,digest:spec.digest??null,outcome:outcome.kind==="exit"?`exit ${outcome.code}${outcome.killed?` (${outcome.killed})`:""}`:outcome.kind==="reload"?"graceful reload":`early: ${outcome.reason}`,tail:outcome.tail??[]});
  await recordBootFaultV1(root,state.get().attempts,limits).catch(()=>{});
  return outcome;
 };
 const environment=context.environment??process.env;
 const stepped=async(step,work,fallback)=>{state.set({step,stepSinceMs:Date.now()});try{return await timed(work(),limits.stepMs);}catch(error){say(`The boot step ${step} did not finish within ${Math.round(limits.stepMs/1000)} s and is skipped (${String(error?.message??error).slice(0,200)}) / Der Boot-Schritt ${step} wurde nicht innerhalb von ${Math.round(limits.stepMs/1000)} s fertig und wird übersprungen (${String(error?.message??error).slice(0,200)})`);return fallback;}finally{state.set({step:null,stepSinceMs:null});}};
 {const removed=clearReplicaTmpV1(root);if(removed!==null&&removed>0)say(`Cleared ${removed} leftovers of the replica tmp folder before the start / ${removed} Reste des Replica-tmp-Ordners vor dem Start entfernt`);}
 pruneSnapshots(entry,3);
 const adopting=existsSync(adoptStoreFile(root));
 if(adopting){rmSync(adoptStoreFile(root),{force:true});say("The order adopts the code of the store: no code of the worktree is started / Der Auftrag übernimmt den Code des Stores: kein Code des Arbeitsverzeichnisses wird gestartet");}
 if(!nativeReleaseHeldV1(root))await stepped("adopt-native",()=>adoptNativeV1(entry,context.storeRoot(),environment,limits,say),"none");
 let native=nativeEngineV1(entry,root,environment);
 if(native===undefined&&engineWordV1(entry)==="auto"&&fileShaV1(nativeFileV1(entry))!==undefined&&await stepped("gate-native",()=>gateNativeV1(entry,nativeReleaseHeldV1(root)?undefined:context.storeRoot(),environment,limits,say),false))native=nativeEngineV1(entry,root,environment);
 if(settleDeadRecoveryV1(root,context.storeRoot(),native!==undefined)==="abandon")say("A recovery that no daemon can finish is ended as exhausted / Eine Wiederherstellung, die kein Daemon beenden kann, wird als erschöpft beendet");
 if(native!==undefined){
  const first=await run({native,script:native.command,base:root,source:"worktree",reason:"",force:false});
  if(first.kind!=="early")return first;
  if(engineWordV1(entry)==="auto")writeGateV1(entry,{ok:false,sha256:fileShaV1(native.command)??null,reason:`the daemon did not start: ${first.reason}`});
  say(`The native daemon does not start (${first.reason}), the script daemon runs instead / Der native Daemon startet nicht (${first.reason}), stattdessen läuft der Skript-Daemon`);
 }
 const worktreeScript=adopting?undefined:supervisorOf(root,moduleRel);
 if(adopting){why="the order adopts the code of the store";rejected=false;}
 else if(worktreeScript!==undefined){
  const attemptedMs=Date.now(),first=await run({script:worktreeScript,base:root,source:"worktree",reason:"",force:false});
  if(first.kind!=="early")return first;
  rejected=first.code===71;why=startFailureV1(root,attemptedMs,first.reason);
  say(`The worktree code does not start (${first.reason}) / Der Code des Arbeitsverzeichnisses startet nicht (${first.reason})`);
 }else{why="the replica script is missing";say("The worktree has no replica script / Das Arbeitsverzeichnis hat kein Replica-Skript");}
 const reason=rejected?"the code on disk ran before and was superseded":`the worktree code does not start: ${why}`,tried=new Set();
 const goodDirectory=lastGoodDirectoryV1(entry),good=intact(goodDirectory);
 const fallback=async(directory,digest,source)=>{
  tried.add(digest);
  const script=supervisorOf(join(directory,"files"),moduleRel),lacking=sealedMissingImportsV1(directory);
  if(script===undefined)return undefined;
  if(lacking.length>0){refuse(entry,digest,now(),limits);say(`The sealed code ${directory} is incomplete (${lacking[0].path} imports ${lacking[0].target}, ${lacking.length} missing in all) and is skipped / Der versiegelte Code ${directory} ist unvollständig (${lacking[0].path} importiert ${lacking[0].target}, insgesamt ${lacking.length} fehlen) und wird übersprungen`);return undefined;}
  say(`Running the sealed code ${directory} until the worktree code starts again / Der versiegelte Code ${directory} läuft, bis der Code des Arbeitsverzeichnisses wieder startet`);
  const outcome=await run({script,base:join(directory,"files"),source,reason,force:false,watch:module,digest});
  if(outcome.kind!=="early")return outcome;
  refuse(entry,digest,now(),limits);
  return undefined;
 };
 const greenStore=context.storeRoot(),floor=greenStore===undefined?undefined:await pinFloorV1(greenStore,limits),sealedLocals=snapshotsOf([join(root,".cache","f","k"),join(entry,"code")],entry,now()).filter(item=>aboveFloorV1(item.createdMs,floor));
 if(floor!==undefined)say(`Fallback code older than the pinned code (${new Date(floor).toISOString()}) is never run / Rückfallcode, der älter ist als der festgelegte Code (${new Date(floor).toISOString()}), läuft nie`);
 if(!rejected&&worktreeScript!==undefined&&incompleteWorktreeV1(why)){
  const healed=await stepped("hydrate",()=>hydrateIncompleteV1({root,entry,store:greenStore,floor,sealedLocals,limits,say,now}),{created:0});
  if(healed.created>0){
   const attemptedMs=Date.now(),again=await run({script:worktreeScript,base:root,source:"worktree",reason:"",force:false});
   if(again.kind!=="early")return again;
   why=startFailureV1(root,attemptedMs,again.reason);
   say(`The worktree code still does not start after the files were put in place (${again.reason}) / Der Code des Arbeitsverzeichnisses startet auch nach dem Einsetzen der Dateien nicht (${again.reason})`);
  }
 }
 if(greenStore!==undefined){
  const offers=(await storeOffers(greenStore,entry,limits,now())).filter(offer=>aboveFloorV1(offer.createdMs,floor));
  for(const step of codeSourcePlanV1(good===undefined?sealedLocals:[...sealedLocals,{digest:good.digest,createdMs:Number(good.createdMs)||0}],offers)){
   if(step.source!=="store")break;
   if(signal.aborted)return {kind:"exit",code:143};
   if(tried.has(step.digest))continue;
   const directory=await fetchOffer(entry,offers.find(offer=>offer.digest===step.digest),limits,donorDirectoriesV1(root,entry));
   if(directory===undefined){say(`The green code ${step.digest.slice(0,12)} of the store could not be fetched or its hashes differ / Der grüne Code ${step.digest.slice(0,12)} des Stores konnte nicht geholt werden oder seine Hashes weichen ab`);continue;}
   const outcome=await fallback(directory,step.digest,"store");
   if(outcome!==undefined){pruneSnapshots(entry,3);return outcome;}
  }
 }
 if(good!==undefined&&aboveFloorV1(Number(good.createdMs)||0,floor)&&sealedMissingImportsV1(goodDirectory).length===0){
  const finding={code:"worktree-code-fallback",digest:good.digest,reason:why,en:`The worktree code does not start (${why}); the last good code ${good.digest.slice(0,12)} runs, never an older sealed code, and the state is kept as it is`,de:`Der Code des Arbeitsverzeichnisses startet nicht (${why}); der zuletzt gute Code ${good.digest.slice(0,12)} läuft, nie ein älterer versiegelter Code, und der Zustand bleibt unverändert`};
  say(`${finding.en} / ${finding.de}`);
  const script=supervisorOf(join(goodDirectory,"files"),moduleRel);
  if(script!==undefined){
   tried.add(good.digest);
   const outcome=await run({script,base:join(goodDirectory,"files"),source:"last-good",reason,force:false,watch:module,digest:good.digest,finding});
   if(outcome.kind!=="early")return outcome;
   say(`The last good code does not start (${outcome.reason}), the sealed codes at or above the pinned code are tried / Der zuletzt gute Code startet nicht (${outcome.reason}), die versiegelten Codes ab dem festgelegten Code werden versucht`);
  }
  state.set({reason:`${why}; the last good code does not start either / ${why}; auch der zuletzt gute Code startet nicht`,finding});
 }
 for(const snapshot of snapshotsOf([join(root,".cache","f","k"),join(entry,"code")],entry,now()).filter(item=>aboveFloorV1(item.createdMs,floor))){
  if(signal.aborted)return {kind:"exit",code:143};
  if(intact(snapshot.directory)===undefined){say(`The sealed code ${snapshot.directory} is damaged and skipped / Der versiegelte Code ${snapshot.directory} ist beschädigt und wird übersprungen`);continue;}
  const outcome=await fallback(snapshot.directory,snapshot.digest,"snapshot");
  if(outcome!==undefined)return outcome;
 }
 const store=context.storeRoot();
 if(store!==undefined)for(const offer of (await storeOffers(store,entry,limits,now())).filter(offer=>aboveFloorV1(offer.createdMs,floor))){
  if(signal.aborted)return {kind:"exit",code:143};
  if(tried.has(offer.digest))continue;
  const directory=await fetchOffer(entry,offer,limits,donorDirectoriesV1(root,entry));
  if(directory===undefined){say(`The code ${offer.digest.slice(0,12)} of the store could not be fetched or its hashes differ / Der Code ${offer.digest.slice(0,12)} des Stores konnte nicht geholt werden oder seine Hashes weichen ab`);continue;}
  const outcome=await fallback(directory,offer.digest,"store");
  if(outcome!==undefined){pruneSnapshots(entry,3);return outcome;}
 }
 if(rejected&&worktreeScript!==undefined){
  say("No sealed code starts either, running the worktree code after all / Auch kein versiegelter Code startet, der Code des Arbeitsverzeichnisses läuft trotzdem");
  const last=await run({script:worktreeScript,base:root,source:"worktree",reason:"",force:true});
  if(last.kind!=="early")return last;
 }
 state.set({reason:store===undefined&&!existsSync(join(root,".cache","f","machine.json"))?`${why}; the store is unknown`:floor===undefined?why:`${why}; no code at or above the pinned code starts, the daemon stays stopped / ${why}; kein Code ab dem festgelegten Code startet, der Daemon bleibt gestoppt`});
 return {kind:"none"};
}

/** 🥾️ The boot loop: it runs the daemon from the first code that starts, in this order, and never ends by itself. (1) The code of the worktree, as the child process of its supervisor file. (2) The newest sealed snapshot below `<worktree>/.cache/f/k` or `<entry>/code` that is intact (every file hash checked) and not refused. (3) A snapshot of `<store>/v1/bootstrap/code/<digest>/`, ranked by fresh attestations, fetched with a per-file sha256 check into `<entry>/code`. (4) The worktree code once more, forced, when it was refused only as a revert. A start that ends early (not ready or under `earlyMs`) with an error moves on to the next code and refuses a failing snapshot for `refuseMs`; a verified graceful reload starts a new worker under the same boot owner. Unmarked exit 0, exit 75 and actual stop end the owner, while a late crash is restarted with bounded delay. With nothing runnable the loop writes `state.json` (phase `exhausted`, reasons, attempts, the next try) and polls again after a doubling backoff. A missing worktree is the phase `waiting`. `context`: `entry`, `worktree`, `moduleRel`, `storeRoot` (function), `environment`, `limits`, `args`, `say`. */
export async function runBootV1(context,signal){
 context={...context,say:notesV1(context.entry,context.say)};
 const startedMs=Date.now(),state=stateOf(context.entry,startedMs),full={...context,root:context.worktree,signal,state,upgrade:{ready:false,running:false,at:0},takeover:{running:false,staged:false,at:Date.now()}};
 attachFixedImagesInBackgroundV1(context.worktree);
 const watchdog=context.limits.stallMs>0?startWatchdogV1({entry:context.entry,stallMs:context.limits.stallMs,pollMs:Math.max(10,Math.min(1000,Math.floor(context.limits.stallMs/4))),kill:(context.environment??process.env).SEMIO_FLEET_ENTRY_STALL_KILL!=="0"}):undefined;
 const runPrune=()=>{const gone=pruneRunsV1(context.worktree);if(gone.length>0)context.say?.(`Pruned ${gone.length} old run folders by the bound of the product / ${gone.length} alte Lauf-Ordner nach der Grenze des Produkts entfernt`);};
 const runPruneFirst=setTimeout(runPrune,30_000),runPruneDaily=setInterval(runPrune,86_400_000);runPruneFirst.unref?.();runPruneDaily.unref?.();
 void confirmDirected(context.worktree,context.limits.storeMs);
 const beat=setInterval(()=>{state.set({});},10_000);beat.unref?.();
 let gateSeen="";const gateWatch=setInterval(()=>{
  try{
   const environment=context.environment??process.env,directory=gateDirectoryV1(context.entry,environment,process.platform);
   if(directory===undefined)return;
   const stampOf=()=>[join(directory,"mesh.mjs"),join(directory,"mesh-schema.json")].map(file=>{try{const info=statSync(file);return `${info.size}:${info.mtimeMs}`;}catch{return "none";}}).join("|")+`|${JSON.stringify(gateClosureMissingV1({entry:context.entry,environment}).missing)}`;
   if(stampOf()===gateSeen)return;
   const moduleRel=readJson(join(context.entry,"entry.json"))?.module??moduleRelativeV1,result=healGateV1({entry:context.entry,from:join(context.worktree,...moduleRel.split("/"),"🔁️replica","🥾️entry"),environment});
   if(result.action==="restored"||result.action==="refreshed")context.say(`The installed gate differed from the sealed one and was put back (${result.action}) / Das installierte Tor wich vom versiegelten ab und wurde zurückgesetzt (${result.action})`);
   enrolMeshV1({directory,worktree:context.worktree,run:context.enrolRun});
   gateSeen=stampOf();
  }catch{}
 },Math.max(50,context.limits.gateWatchMs));gateWatch.unref?.();
 try{
  let wait=context.limits.backoffMs,crashes=[];
  const disk={child:null,atMs:0};
  for(;;){
   if(signal.aborted)return 143;
   freeDiskInBackgroundV1({entry:context.entry,environment:context.environment??process.env,state:disk,say:context.say});
   state.set({step:"channel",stepSinceMs:Date.now()});
   await timed(bootChannelV1({entry:context.entry,store:context.storeRoot(),worktree:context.worktree,moduleRel:context.moduleRel,environment:context.environment,limits:context.limits,say:context.say,signal}),context.limits.channelInstallMs+context.limits.stepMs).catch(()=>"idle");
   state.set({step:null,stepSinceMs:null});
   if(bootRefreshDueV1(context.entry)){context.say("A newer boot program is installed, this boot stage exits to be started again from it / Ein neueres Boot-Programm ist installiert, diese Boot-Stufe endet, um daraus neu zu starten");return 75;}
   const result=await cycle(full);
   if(result.kind==="reload"){
    const delay=context.limits.backoffMs;
    state.set({phase:"starting",reason:"daemon requested a graceful reload",nextMs:Date.now()+delay});
    context.say("The daemon requested a graceful reload and will restart inside the running boot stage / Der Daemon hat ein geordnetes Neuladen angefordert und startet innerhalb der laufenden Boot-Stufe neu");
    await (context.pause??pause)(delay,signal);
    continue;
   }
   if(result.kind==="exit"){
    if(result.code===0||result.code===74||result.code===75||signal.aborted)return result.code;
    const now=Date.now();
    crashes=[...crashes.filter(at=>now-at<600_000),now];
    const delay=Math.min(context.limits.backoffMs*2**(crashes.length-1),context.limits.backoffMaxMs);
    state.set({phase:"starting",reason:`daemon exit ${result.code}`,nextMs:now+delay});
    context.say(`The daemon ended with ${result.code}; the boot stage starts it again in ${Math.round(delay/1000)} s, the service manager sees no exit / Der Daemon endete mit ${result.code}; die Boot-Stufe startet ihn in ${Math.round(delay/1000)} s neu, der Dienstverwalter sieht kein Ende`);
    await (context.pause??pause)(delay,signal);
    continue;
   }
   if(signal.aborted)return 143;
   const waiting=state.get().phase==="waiting"&&!existsSync(context.worktree);
   state.set({phase:waiting?"waiting":"exhausted",nextMs:Date.now()+wait});
   context.say(`${waiting?"Waiting for the worktree":"No replica code starts"}, trying again in ${Math.round(wait/1000)} s / ${waiting?"Warten auf das Arbeitsverzeichnis":"Kein Replica-Code startet"}, nächster Versuch in ${Math.round(wait/1000)} s`);
   await (context.pause??pause)(wait,signal);
   wait=Math.min(wait*2,context.limits.backoffMaxMs);
  }
 }finally{clearInterval(beat);clearInterval(gateWatch);clearTimeout(runPruneFirst);clearInterval(runPruneDaily);watchdog?.stop();}
}

/** 🖼️ Attaches the fixed images of the build caches that a reboot or crash detached, in a process of its own that nobody waits for: the daemon starts first and independently, because a hung `diskutil` (a wedged disk arbitration) must never stop the shared tree from replicating. The code is the worktree's shared module (macOS only; every other platform keeps the caches in plain directories).
 * @see ../../../🖼️fixed-images/🟨️.mjs */
function attachFixedImagesInBackgroundV1(worktree){
 try{
  const file=join(worktree,...moduleRelativeV1.split("/"),"🖼️fixed-images","🟨️.mjs");
  if(!existsSync(file))return;
  const code=`import(${JSON.stringify(pathToFileURL(file).href)}).then(shared=>shared.attachFixedImagesV1(${JSON.stringify(worktree)},{say(){}}))`;
  const child=spawn(process.execPath,["-e",code],{detached:true,stdio:"ignore"});
  child.on("error",()=>{});child.unref();
 }catch{}
}

/** 🧹️ The disk floor of the sealed gate of this entry (`Policy.disk.floorBytes` of its mesh schema) and the free bytes of the account's volume, or `undefined` without a sealed gate. */
export function diskPressureV1(entry,environment=process.env,free=()=>statfsFreeBytesSyncV1(environment.HOME??environment.USERPROFILE??homedir())){
 try{
  const floorBytes=readJson(join(entry,"gate","🧬️schema","🔣️.json"))?.definitions?.Policy?.const?.disk?.floorBytes,freeBytes=free();
  return Number.isSafeInteger(floorBytes)&&Number.isFinite(freeBytes)?{floorBytes,freeBytes,below:freeBytes<floorBytes}:undefined;
 }catch{return undefined;}
}

/** 🧹️ Frees disk before the daemon starts, never in its way: when the free space is below the floor of the sealed gate, the gate's own `collect` (the tiers of the mesh verb, build images only below their hard floor and never a held or recently written one) runs in a child process of its own that nobody waits for, so a machine whose disk is full heals itself without a person and without the daemon, which starts first and independently. At most one run is alive and a new one starts at the earliest `intervalMs` after the last. Resolves to `{action}`: `skipped` (no sealed gate, enough space, still running or too soon) or `started`.
 * @see ../🧷️sidecars/🕸️mesh/🟨️.mjs `meshCollectV1` */
export function freeDiskInBackgroundV1({entry,environment=process.env,state={child:null,atMs:0},intervalMs=600_000,now=Date.now(),say=()=>{},free}){
 const gate=join(entry,"gate","🟨️.mjs"),pressure=diskPressureV1(entry,environment,free);
 if(pressure===undefined||!pressure.below||!existsSync(gate))return {action:"skipped"};
 if(state.child!==null&&state.child.exitCode===null&&state.child.signalCode===null)return {action:"skipped"};
 if(now-state.atMs<intervalMs)return {action:"skipped"};
 try{
  const child=spawn(process.execPath,[gate,"collect"],{detached:true,stdio:"ignore",env:environment});
  child.on("error",()=>{});child.unref();state.child=child;state.atMs=now;
  say(`Free space is below the floor (${Math.round(pressure.freeBytes/2**30*10)/10} of ${Math.round(pressure.floorBytes/2**30)} GiB), the gate collects disk in the background before the daemon starts / Der freie Platz liegt unter der Grenze (${Math.round(pressure.freeBytes/2**30*10)/10} von ${Math.round(pressure.floorBytes/2**30)} GiB), das Tor räumt im Hintergrund auf, bevor der Daemon startet`);
  return {action:"started"};
 }catch{return {action:"skipped"};}
}

/** ⚖️ The factor (1 to 10) by which the self-test bounds grow on a loaded machine: the one-minute load average per core, rounded up, and never below `SEMIO_FLEET_ENTRY_SELFTEST_SCALE` (a test or an operator that knows a burst of load is coming; the load average lags a burst). A start that needs three seconds on an idle machine needs more on one that runs a fleet of builds, and the self-test must judge the program, not the load. */
export function selfTestScaleV1(load=loadavg()[0],cores=cpus().length,environment=process.env){const floor=Number(environment.SEMIO_FLEET_ENTRY_SELFTEST_SCALE);return Math.min(10,Math.max(Number.isFinite(floor)&&floor>=1?Math.floor(floor):1,Math.ceil(load/Math.max(1,cores))));}

/** 🧪️ Proves this boot program on throwaway directories before it may be installed: (A) a worktree whose supervisor starts is run, found ready and stopped by an abort with code 0; (B) a worktree whose supervisor fails with 70 falls back to a sealed snapshot in the entry directory, which starts. Resolves to `undefined` when both hold, else to the reason. */
export async function selfTestV1(options={}){
 const scale=options.scale??selfTestScaleV1(),base=mkdtempSync(join(tmpdir(),"semio-entry-selftest-"));
 try{
  const relative="m",limits={...limitsV1({}),earlyMs:3000*scale,readyMs:8000*scale,graceMs:3000*scale,pollMs:20,backoffMs:20,backoffMaxMs:40,refuseMs:60_000};
  const working=`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT;\nmkdirSync(join(root,".cache","f","boot"),{recursive:true});\nwriteFileSync(join(root,"ran.txt"),process.env.SEMIO_FLEET_BOOT_SOURCE);\nwriteFileSync(join(root,".cache","f","boot","ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nprocess.on("SIGTERM",()=>{process.exit(0);});\nsetInterval(()=>{},1000);\n`;
  const supervisor=(root,body)=>{const file=join(root,relative,"🔁️replica","🛟️supervisor","🟦️.ts");mkdirSync(dirname(file),{recursive:true});writeFileSync(file,body);return file;};
  for(const scenario of ["worktree","snapshot"]){
   const root=join(base,scenario,"wt"),entry=join(base,scenario,"entry");
   mkdirSync(root,{recursive:true});mkdirSync(entry,{recursive:true});
   supervisor(root,scenario==="worktree"?working:"process.exit(70);\n");
   if(scenario==="snapshot"){
    const body=working,digest=sha("snapshot"),directory=join(entry,"code",digest);
    supervisor(join(directory,"files"),body);
    writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs:1,moduleRoot:relative,files:[{path:`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,bytes:Buffer.byteLength(body),sha256:sha(body)}]}));
   }
   const controller=new AbortController(),lines=[],context={entry,worktree:root,moduleRel:relative,storeRoot:()=>undefined,environment:{...process.env},limits,args:["run"],say:line=>lines.push(line)};
   const finished=runBootV1(context,controller.signal);
   const end=Date.now()+20_000*scale;
   const ranText=()=>{try{return readFileSync(join(root,"ran.txt"),"utf8");}catch{return "";}};
   while(ranText()===""&&Date.now()<end)await new Promise(done=>setTimeout(done,20));
   const ranWhere=ranText();
   while(readJson(join(entry,"state.json"))?.phase!=="running"&&Date.now()<end)await new Promise(done=>setTimeout(done,20));
   const phase=readJson(join(entry,"state.json"))?.phase;
   controller.abort();
   const code=await Promise.race([finished,new Promise(done=>setTimeout(()=>done("timeout"),15_000*scale))]);
   if(ranWhere!==scenario)return `scenario ${scenario}: the code ran from "${ranWhere}"`;
   if(phase!=="running")return `scenario ${scenario}: the state was "${phase}"`;
   if(code!==0&&code!==143)return `scenario ${scenario}: the loop ended with ${code}`;
  }
  return undefined;
 }catch(error){return text(error);}
 finally{rmSync(base,{recursive:true,force:true});}
}

/** 🔍️ Checks the installed files against `entry.json`: returns the list of problems (empty when the installation is intact). */
export function verifyV1(entry){
 const manifest=readJson(join(entry,"entry.json")),problems=[];
 if(manifest===undefined||typeof manifest.files!=="object"||manifest.files===null)return ["entry.json is missing or unreadable"];
 for(const [name,expected] of Object.entries(manifest.files)){
  try{if(sha(readFileSync(join(entry,name)))!==expected.sha256)problems.push(`${name} differs`);}catch{problems.push(`${name} is missing`);}
 }
 return problems;
}

/** 📥️ Installs the boot program that lives in this file's directory into `entry`: the three files `boot.mjs`, `boot.sh`, `boot.ps1` (this directory's `.mjs`, `.sh` and `.ps1`), the one-line file `worktree` and, last, `entry.json` with the version, the sha256 and byte count of every file, the worktree, the module path and the store. It never installs a version below the installed one, and not the same version again unless the installation is damaged; it installs nothing that failed its own self-test (`selfTestV1`); the previous `boot.mjs` stays as `boot.prev.mjs`; every file is replaced by a rename. A program installed for another worktree that still holds a machine identity is not taken over unless `takeOver` is set (provisioning and relocation set it), so a scratch worktree of a test or a second checkout never redirects the service of the machine. Result `action`: `installed`, `current`, `refused-downgrade`, `refused-same-version`, `refused-selftest`, `refused-foreign` or `refused-incomplete`. */
export async function installV1(options){
 const {entry,worktree,store=null,moduleRel=moduleRelativeV1,takeOver=false,from=dirname(fileURLToPath(import.meta.url)),environment=process.env,program=loadedProgramV1,selfTest=selfTestV1}=options,now=options.now??Date.now();
 const sources={};
 for(const name of readdirSync(from).sort()){const target=installedNames[extname(name)];if(target!==undefined&&!(target in sources))sources[target]=readFileSync(join(from,name));}
 if(Object.keys(sources).length!==3)return {action:"refused-incomplete",version:bootVersionV1,reason:`the source ${from} lacks one of boot.mjs, boot.sh, boot.ps1`};
 const tree=statfsReaderFileV1===undefined&&typeof store==="string"?sealedTreeV1(store,program):undefined;
 if(statfsReaderFileV1===undefined){
  if(tree===undefined)return {action:"refused-incomplete",version:bootVersionV1,reason:"no statfs reader beside this program and no sealed snapshot of the store holds it"};
  readerOverrideV1=resolve(tree,bootChannelPolicyV1.readerSource);
 }
 sources[bootChannelPolicyV1.readerFile]=readFileSync(readerFileV1());
 sources[bootChannelPolicyV1.closureFile]=readFileSync(gateClosureFileV1);
 if(sha(sources["boot.mjs"])!==sha(program))return {action:"refused-incomplete",version:bootVersionV1,reason:"the program that installs is not the one of the source directory (it changed after this program was loaded)"};
 const manifest=readJson(join(entry,"entry.json")),problems=manifest===undefined?["no manifest"]:verifyV1(entry),hashes=Object.fromEntries(Object.entries(sources).map(([name,data])=>[name,{sha256:sha(data),bytes:data.length}]));
 const metadata=()=>({worktree,module:moduleRel,store});
 if(manifest!==undefined){
  if(!takeOver&&typeof manifest.worktree==="string"&&resolve(manifest.worktree)!==resolve(worktree)&&existsSync(join(manifest.worktree,".cache","f","machine.json")))return {action:"refused-foreign",version:bootVersionV1,reason:`the boot program belongs to the worktree ${manifest.worktree}`};
  if(manifest.bootVersion>bootVersionV1)return {action:"refused-downgrade",version:bootVersionV1,installed:manifest.bootVersion};
  if(manifest.bootVersion===bootVersionV1&&problems.length===0){
   const differing=Object.entries(hashes).filter(([name,item])=>manifest.files?.[name]?.sha256!==item.sha256).map(([name])=>name);
   if(differing.length>0)return {action:"refused-same-version",version:bootVersionV1,reason:`the source differs from the installed program of the same version in ${differing.join(", ")}, raise bootVersionV1`};
   const changed=JSON.stringify(metadata())!==JSON.stringify({worktree:manifest.worktree,module:manifest.module,store:manifest.store});
   if(changed){writeAtomic(join(entry,"worktree"),`${worktree}\n`);writeAtomic(join(entry,"entry.json"),JSON.stringify({...manifest,...metadata(),installedMs:now}));}
   return {action:"current",version:bootVersionV1,changed,gate:refreshGateV1({from:tree??from,environment,entry})};
  }
 }
 const failure=await selfTest();
 if(failure!==undefined)return {action:"refused-selftest",version:bootVersionV1,reason:failure};
 mkdirSync(entry,{recursive:true});
 const temporary=join(entry,`.tmp-${randomBytes(6).toString("hex")}`);
 try{
  mkdirSync(temporary,{recursive:true});
  for(const [name,data] of Object.entries(sources)){mkdirSync(dirname(join(temporary,name)),{recursive:true});writeFileSync(join(temporary,name),data);if(name==="boot.sh")chmodSync(join(temporary,name),0o755);if(sha(readFileSync(join(temporary,name)))!==hashes[name].sha256)throw Error(`${name} was not written completely`);}
  const previous=existsSync(join(entry,"boot.mjs"))&&manifest?.files?.["boot.mjs"]!==undefined&&sha(readFileSync(join(entry,"boot.mjs")))===manifest.files["boot.mjs"].sha256?readFileSync(join(entry,"boot.mjs")):undefined;
  if(previous!==undefined)writeAtomic(join(entry,"boot.prev.mjs"),previous);
  mkdirSync(dirname(join(entry,bootChannelPolicyV1.readerFile)),{recursive:true});mkdirSync(dirname(join(entry,bootChannelPolicyV1.closureFile)),{recursive:true});
  for(const name of [bootChannelPolicyV1.readerFile,bootChannelPolicyV1.closureFile,"boot.sh","boot.ps1","boot.mjs"])renameSync(join(temporary,name),join(entry,name));
  writeAtomic(join(entry,"worktree"),`${worktree}\n`);
  writeAtomic(join(entry,"entry.json"),JSON.stringify({version:1,bootVersion:bootVersionV1,files:hashes,...previous===undefined?{}:{previous:{sha256:sha(previous)}},...metadata(),installedMs:now}));
  return {action:"installed",version:bootVersionV1,gate:refreshGateV1({from:tree??from,environment,entry})};
 }finally{rmSync(temporary,{recursive:true,force:true});}
}

function option(argv,name){const index=argv.indexOf(`--${name}`);return index<0?undefined:argv[index+1];}

async function main(argv){
 const [command="run"]=argv,environment=process.env,entry=entryDirectoryV1(environment);
 if(command==="self-test"){const failure=await selfTestV1();process.stdout.write(failure===undefined?`boot-self-test-ok ${bootVersionV1}\n`:`boot-self-test-failed ${failure}\n`);return failure===undefined?0:1;}
 if(command==="verify"){const problems=verifyV1(entry);process.stdout.write(`${JSON.stringify({ok:problems.length===0,problems})}\n`);return problems.length===0?0:1;}
 if(command==="held"){
  const worktree=option(argv,"worktree")??readJson(join(entry,"entry.json"))?.worktree??readFileSync(join(entry,"worktree"),"utf8").trim(),row=lockHolderV1(worktree),held=row.state==="record"&&holderAliveV1({pid:row.pid,startMs:row.startMs},{ageMs:row.ageMs});
  process.stdout.write(`${JSON.stringify({held,state:row.state,pid:row.pid})}\n`);
  return held?0:1;
 }
 if(command==="state"){process.stdout.write(`${JSON.stringify(readJson(join(entry,"state.json"))??null)}\n`);return 0;}
 if(command==="install"){
  const worktree=option(argv,"worktree");
  if(worktree===undefined){process.stderr.write("install needs --worktree <path>\n");return 2;}
  const result=await installV1({entry,worktree:resolve(worktree),store:option(argv,"store")??null,moduleRel:option(argv,"module")??moduleRelativeV1,takeOver:argv.includes("--take-over")});
  process.stdout.write(`${JSON.stringify(result)}\n`);
  return result.action==="installed"||result.action==="current"?0:3;
 }
 if(command==="promote"){
  const flight=option(argv,"flight"),given=option(argv,"target"),digest=option(argv,"sha256"),worktree=option(argv,"worktree"),store=option(argv,"store")??(worktree===undefined?undefined:readJson(join(resolve(worktree),".cache","f","machine.json"))?.storeRoot)??readJson(join(entry,"entry.json"))?.store;
  if(flight===undefined||typeof store!=="string"||store===""||(digest!==undefined&&given===undefined)){process.stderr.write("promote needs --flight <id>, a store (--store <path>, the --worktree of a checkout or the one of the entry) and --target <target> with --sha256\n");return 2;}
  const base=join(store,...nativePublicationV1.directory);let targets=[given];
  if(given===undefined)try{targets=readdirSync(base).filter(name=>!name.startsWith("."));}catch{targets=[];}
  const results=targets.map(target=>{try{return promoteNativeV1(store,{target,sha256:digest,flight});}catch(error){return {promoted:false,already:false,target,reason:text(error)};}});
  process.stdout.write(`${JSON.stringify({results})}\n`);
  return results.some(row=>row.reason!==undefined)||results.length===0?3:0;
 }
 if(command==="withdraw"){
  const given=option(argv,"target"),digest=option(argv,"sha256"),reason=option(argv,"reason"),worktree=option(argv,"worktree"),machine=worktree===undefined?undefined:readJson(join(resolve(worktree),".cache","f","machine.json")),by=option(argv,"by")??machine?.originId??"",store=option(argv,"store")??machine?.storeRoot??readJson(join(entry,"entry.json"))?.store;
  if(digest===undefined||reason===undefined||by===""||typeof store!=="string"||store===""){process.stderr.write(`${withdrawalTextV1("reason")}: withdraw needs --sha256 <sha256>, --reason <text>, a store (--store <path> or the --worktree of a checkout) and --by <origin> unless the worktree names its origin; --target defaults to this machine\n`);return 2;}
  try{
   const result=withdrawNativeV1(store,{target:given??targetV1(),sha256:digest,reason,by});
   process.stdout.write(`${JSON.stringify({...result,message:withdrawalTextV1(result.already?"already":"withdrawn",{sha:digest,target:result.target,reason})})}\n`);
   return 0;
  }catch(error){process.stdout.write(`${JSON.stringify({withdrawn:false,already:false,reason:text(error)})}\n`);return 3;}
 }
 if(command==="stage-native"){
  const binary=option(argv,"binary");
  if(binary===undefined){process.stderr.write("stage-native needs --binary <file>\n");return 2;}
  const result=await stageNativeV1(entry,resolve(binary),environment,limitsV1(environment),line=>{process.stdout.write(stampLineV1(Date.now(),line)+"\n");});
  process.stdout.write(`${JSON.stringify(result)}\n`);
  return result.action==="refused"?3:0;
 }
 if(command!=="run"){process.stderr.write(`unknown command ${command}\n`);return 2;}
 const controller=new AbortController(),stop=()=>{controller.abort();},parent=process.ppid;
 for(const name of process.platform==="win32"?["SIGINT","SIGTERM","SIGBREAK","SIGHUP"]:["SIGINT","SIGTERM"])process.once(name,stop);
 if(parent>1)setInterval(()=>{try{process.kill(parent,0);}catch(error){if(error.code!=="EPERM")stop();}},2000).unref();
 const manifest=()=>readJson(join(entry,"entry.json")),worktree=environment.SEMIO_FLEET_BOOT_ROOT??manifest()?.worktree??(()=>{try{return readFileSync(join(entry,"worktree"),"utf8").trim();}catch{return undefined;}})();
 const say=line=>{process.stdout.write(stampLineV1(Date.now(),line)+"\n");};
 startLogRotationV1();
 if(worktree===undefined||worktree===""){say(`No worktree is configured in ${entry} / In ${entry} ist kein Arbeitsverzeichnis eingerichtet`);return 2;}
 const storeRoot=()=>readJson(join(worktree,".cache","f","machine.json"))?.storeRoot??manifest()?.store??undefined;
 return runBootV1({entry,worktree,moduleRel:manifest()?.module??moduleRelativeV1,storeRoot,environment,limits:limitsV1(environment),args:["run"],say},controller.signal);
}

const entryFile=process.argv[1];
if(entryFile!==undefined&&entryFile!==""&&(()=>{try{return realpathSync(entryFile)===realpathSync(fileURLToPath(import.meta.url));}catch{return false;}})()){
 process.exitCode=await main(process.argv.slice(2));
 const drain=stream=>new Promise(done=>{try{stream.write("",()=>done());}catch{done();}});
 await Promise.race([Promise.all([drain(process.stdout),drain(process.stderr)]),new Promise(done=>setTimeout(done,500))]);
 process.exit(process.exitCode);
}
