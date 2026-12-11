#!/usr/bin/env bun
import {spawn} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {promises as fs,chmodSync,copyFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,truncateSync,writeFileSync} from "node:fs";
import {cpus,homedir,loadavg,tmpdir} from "node:os";
import {basename,dirname,extname,join,posix,relative,resolve,sep,win32} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

/** 🔢️ Version of the installed boot program, which moves forward only after its own self-test. */
export const bootVersionV1=20;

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
const timed=(work,milliseconds)=>new Promise((done,fail)=>{const timer=setTimeout(()=>{fail(Error(`no answer within ${milliseconds} ms`));},milliseconds);work.then(value=>{clearTimeout(timer);done(value);},error=>{clearTimeout(timer);fail(error);});});
const pause=(milliseconds,signal)=>new Promise(done=>{if(signal.aborted)return done();const finish=()=>{clearTimeout(timer);signal.removeEventListener("abort",finish);done();},timer=setTimeout(finish,milliseconds);signal.addEventListener("abort",finish,{once:true});});
const ownSha=(()=>{try{return sha(readFileSync(fileURLToPath(import.meta.url)));}catch{return undefined;}})();
const directedFile=root=>join(root,".cache","f","boot","directed-restart.json");
const handledFile=root=>join(root,".cache","f","boot","directed-handled.json");
const envMs=(environment,name,fallback,minimum)=>{const value=Number(environment[name]);return Number.isFinite(value)&&value>=minimum?value:fallback;};
const directiveKeys=["version","originId","by","sequence","wallMs","reason","drainMs"];

/** 🔎️ The verdict on the content of an order file for the boot stage (`SupervisorDirective` of the supervisor schema; twin of `directiveVerdictV1` in `../🛟️supervisor/🟦️.ts` and `directive_verdict` of its Rust crate, all three play the same fixture rows): `idle` when there is no file or its sequence was handled, `refused` when it is no closed order (`shape`) or names another origin (`origin`), else `due`.
 * @see ../🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json `directive` */
export function directiveVerdictV1(value,originId,handled){
 if(value===undefined)return {kind:"idle"};
 if(typeof value!=="object"||value===null||Array.isArray(value))return {kind:"refused",why:"shape"};
 const count=(item,low,high)=>typeof item==="number"&&Number.isInteger(item)&&item>=low&&item<=high;
 if(Object.keys(value).some(key=>!directiveKeys.includes(key))||value.version!==1||typeof value.originId!=="string"||typeof value.by!=="string"||!/^[A-Za-z0-9._-]{1,64}$/u.test(value.by)||!count(value.sequence,1,Number.MAX_SAFE_INTEGER)||!count(value.wallMs,0,Number.MAX_SAFE_INTEGER)||typeof value.reason!=="string"||value.reason.length>500||(value.drainMs!==undefined&&!count(value.drainMs,1000,300_000)))return {kind:"refused",why:"shape"};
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
const restartFile=root=>join(root,".cache","f","boot","loop-blocked-restart.json");
const installedNames=Object.freeze({".mjs":"boot.mjs",".sh":"boot.sh",".ps1":"boot.ps1"});

/** 📂️ The per-account directory of the installed boot program, outside every worktree and writable without privileges: `~/Library/Application Support/semio/fleet/entry` on macOS (not a folder that asks for consent, unlike Documents), `$XDG_DATA_HOME/semio/fleet/entry` (default `~/.local/share`) on Linux and `%LOCALAPPDATA%\semio\fleet\entry` on Windows. `SEMIO_FLEET_ENTRY_DIR` overrides it (tests). */
export function entryDirectoryV1(env=process.env,platform=process.platform,home=homedir()){
 const {join:combine}=platform==="win32"?win32:posix;
 return env.SEMIO_FLEET_ENTRY_DIR??(platform==="win32"?combine(env.LOCALAPPDATA??combine(home,"AppData","Local"),"semio","fleet","entry"):platform==="darwin"?combine(home,"Library","Application Support","semio","fleet","entry"):combine(env.XDG_DATA_HOME??combine(home,".local","share"),"semio","fleet","entry"));
}

/** ⏱️ The limits in milliseconds, each overridable by `SEMIO_FLEET_ENTRY_<NAME>`: a start is early while it has not reached its ready state or ran for less than `EARLY_MS`; a daemon not ready after `READY_MS` (which also bounds the boot and open phases), silent for `SILENT_MS` or, once it runs, blocked for `KILL_MS` is killed; a stopping daemon gets `GRACE_MS`; the watch polls every `POLL_MS`; with nothing runnable the program waits `BACKOFF_MS`, doubling up to `BACKOFF_MAX_MS`; the store answers within `STORE_MS`; a refused snapshot is skipped for `REFUSE_MS`. */
export function limitsV1(env=process.env){
 const number=(name,fallback)=>{const raw=env[`SEMIO_FLEET_ENTRY_${name}`],value=raw===undefined||raw===""?NaN:Number(raw);return Number.isFinite(value)&&value>=0?value:fallback;};
 return {earlyMs:number("EARLY_MS",60_000),readyMs:number("READY_MS",900_000),silentMs:number("SILENT_MS",30_000),killMs:number("KILL_MS",120_000),graceMs:number("GRACE_MS",20_000),pollMs:number("POLL_MS",1000),backoffMs:number("BACKOFF_MS",5000),backoffMaxMs:number("BACKOFF_MAX_MS",300_000),storeMs:number("STORE_MS",20_000),refuseMs:number("REFUSE_MS",3_600_000),gateMs:number("GATE_MS",180_000),gateRetryMs:number("GATE_RETRY_MS",600_000),lastGoodMs:number("LAST_GOOD_MS",300_000),dryImportMs:number("DRY_IMPORT_MS",30_000)};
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

/** 📌️ The files of the code a worktree supervisor runs: the closure of its relative imports (read with the transpiler of the runtime when it has one, else every file of the module without tests), as `{path,sha256}` rows below `root` with `/` separators. */
function closureOfV1(root,moduleRel,script){
 const rows=new Map(),queue=[script],scan=globalThis.Bun?.Transpiler===undefined?undefined:new Bun.Transpiler({loader:"ts"});
 if(scan===undefined){
  const walk=directory=>{for(const item of readdirSync(directory,{withFileTypes:true})){if(["node_modules",".cache",".git"].includes(item.name)||item.name.includes("tests"))continue;const path=join(directory,item.name);if(item.isDirectory())walk(path);else if(item.isFile())queue.push(path);}};
  walk(join(root,...moduleRel.split("/")));
 }
 const seen=new Set();
 while(queue.length>0){
  const file=queue.pop();if(seen.has(file))continue;seen.add(file);
  const data=readFileSync(file);rows.set(relative(root,file).split(sep).join("/"),sha(data));
  if(scan===undefined||!/\.(?:ts|tsx|mts|mjs|js)$/u.test(file))continue;
  let imports;try{imports=scan.scanImports(data.toString("utf8"));}catch{continue;}
  for(const record of imports)if(/^\.{1,2}\//u.test(record.path)){const target=resolve(dirname(file),record.path);if(existsSync(target)&&statSync(target).isFile())queue.push(target);}
 }
 return [...rows].sort((left,right)=>left[0]<right[0]?-1:1).map(([path,sha256])=>({path,sha256}));
}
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

function snapshotsOf(directories,entry,now){
 const refused=refusedOf(entry,now),found=new Map();
 for(const base of directories)try{
  for(const item of readdirSync(base,{withFileTypes:true})){
   if(!item.isDirectory()||!/^[0-9a-f]{64}$/u.test(item.name)||refused.has(item.name)||found.has(item.name))continue;
   const seal=readJson(join(base,item.name,"sealed.json"));
   if(seal!==undefined)found.set(item.name,{digest:item.name,createdMs:Number(seal.createdMs)||0,directory:join(base,item.name)});
  }
 }catch{}
 return [...found.values()].sort((left,right)=>right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
}

async function storeOffers(store,entry,limits,now){
 try{
  const refused=refusedOf(entry,now),base=join(store,"v1","bootstrap","code"),attested=new Map(),offers=[];
  const names=(await timed(fs.readdir(base),limits.storeMs)).filter(name=>/^[0-9a-f]{64}$/u.test(name)&&!refused.has(name));
  for(const origin of await timed(fs.readdir(join(store,"v1","origins")),limits.storeMs).catch(()=>[])){
   try{const value=JSON.parse(await timed(fs.readFile(join(store,"v1","origins",origin,"attest.json"),"utf8"),limits.storeMs));if(typeof value.code==="string"&&typeof value.wallMs==="number"&&now-value.wallMs<600_000)attested.set(value.code,(attested.get(value.code)??0)+1);}catch{}
  }
  for(const name of names)try{const seal=JSON.parse(await timed(fs.readFile(join(base,name,"sealed.json"),"utf8"),limits.storeMs));if(seal.digest===name)offers.push({digest:name,createdMs:Number(seal.createdMs)||0,directory:join(base,name)});}catch{}
  return offers.sort((left,right)=>(attested.get(right.digest)??0)-(attested.get(left.digest)??0)||right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
 }catch{return [];}
}

async function fetchOffer(entry,offer,limits){
 const target=join(entry,"code",offer.digest);
 if(intact(target)!==undefined)return target;
 const temporary=join(entry,"code",`.tmp-${randomBytes(8).toString("hex")}`);
 try{
  const sealText=await timed(fs.readFile(join(offer.directory,"sealed.json"),"utf8"),limits.storeMs),seal=JSON.parse(sealText);
  if(seal.digest!==offer.digest||!Array.isArray(seal.files)||seal.files.length===0)throw Error("bad seal");
  for(const file of seal.files){
   if(file.path.split("/").some(part=>part===".."||part===""))throw Error(`bad path ${file.path}`);
   const data=await timed(fs.readFile(join(offer.directory,"files",...file.path.split("/"))),limits.storeMs);
   if(data.length!==file.bytes||sha(data)!==file.sha256)throw Error(`changed ${file.path}`);
   const destination=join(temporary,"files",...file.path.split("/"));
   await fs.mkdir(dirname(destination),{recursive:true});await fs.writeFile(destination,data);
  }
  await fs.writeFile(join(temporary,"sealed.json"),sealText);
  await fs.rm(target,{recursive:true,force:true});
  await fs.rename(temporary,target);
  return target;
 }catch{await fs.rm(temporary,{recursive:true,force:true}).catch(()=>{});return undefined;}
}

function pruneSnapshots(entry,keep){
 try{
  const base=join(entry,"code"),all=readdirSync(base,{withFileTypes:true}).filter(item=>item.isDirectory()&&/^[0-9a-f]{64}$/u.test(item.name)).map(item=>({name:item.name,time:statSync(join(base,item.name)).mtimeMs})).sort((left,right)=>right.time-left.time);
  for(const old of all.slice(keep))rmSync(join(base,old.name),{recursive:true,force:true});
  for(const item of readdirSync(base,{withFileTypes:true}))if(item.name.startsWith(".tmp-")&&Date.now()-statSync(join(base,item.name)).mtimeMs>3_600_000)rmSync(join(base,item.name),{recursive:true,force:true});
 }catch{}
}

function sampled(pid,file,milliseconds){
 return new Promise(done=>{
  if(process.platform!=="darwin"){done(false);return;}
  let finished=false,timer,proc;
  const finish=ok=>{if(finished)return;finished=true;clearTimeout(timer);done(ok);};
  try{proc=spawn("sample",[String(pid),"3","-file",file],{stdio:"ignore",windowsHide:true});}catch{done(false);return;}
  timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(false);},milliseconds);
  proc.on("error",()=>{finish(false);});
  proc.on("close",code=>{finish(code===0&&existsSync(file));});
 });
}

async function recordBlock(root,pid,beat,reason){
 const boot=join(root,".cache","f","boot"),previous=readJson(restartFile(root)),count=(typeof previous?.count==="number"?previous.count:0)+1,name=`loop-blocked-${pid}.sample.txt`;
 const write=sample=>{try{writeAtomic(restartFile(root),JSON.stringify({version:1,count,pid,wallMs:Date.now(),lagMs:beat.lagMs??0,phase:beat.phase??"run",reason,activity:beat.activity??null,sample}));}catch{}};
 write(null);
 if(await sampled(pid,join(boot,name),10_000))write(name);
 try{for(const stale of readdirSync(boot).filter(item=>/^loop-blocked-\d+\.sample\.txt$/u.test(item)&&item!==name).sort().slice(0,-2))rmSync(join(boot,stale),{force:true});}catch{}
}

function upgradeV1(context){
 const box=context.upgrade,environment=context.environment??process.env;
 if(box===undefined||engineWordV1(context.entry)!=="auto")return false;
 if(box.ready){if(nativeEngineV1(context.entry,context.root,environment)!==undefined)return true;box.ready=false;}
 if(!box.running&&Date.now()-box.at>=context.limits.gateRetryMs){
  box.running=true;box.at=Date.now();
  gateNativeV1(context.entry,context.storeRoot(),environment,context.limits,context.say).then(ok=>{box.ready=ok;},()=>{}).finally(()=>{box.running=false;});
 }
 return false;
}

function launch(spec,context){
 const {root,moduleRel,environment,limits,signal,state,say}=context;
 return new Promise(done=>{
  const boot=join(root,".cache","f","boot"),beatFile=join(boot,"beat.json"),readyFile=join(boot,"ready.json"),startedAt=Date.now(),replica=join(root,...moduleRel.split("/"),"🔁️replica"),reloadToken=randomBytes(16).toString("hex");
  let ready=false,waiting=false,stopping=false,switching=false,finished=false,recording=false,killed="",termTimer,ownedBeat,ownedBeatAt=startedAt;
  let directed,directing=false,directedAt=0,refreshAt=startedAt,refreshing=false,chain=Promise.resolve();const refusedSeen=new Set();
  const command=spec.native===undefined?process.execPath:spec.native.command,args=spec.native===undefined?[spec.script,"--boot-child",...context.args]:spec.native.args;
  const proc=spawn(command,args,{cwd:spec.native===undefined&&existsSync(replica)?replica:root,env:{...environment,SEMIO_FLEET_ENTRY:"boot",SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_BOOT_BASE:spec.base,SEMIO_FLEET_BOOT_SOURCE:spec.source,SEMIO_FLEET_BOOT_REASON:spec.reason,SEMIO_FLEET_BOOT_FORCE:spec.force?"1":"",SEMIO_FLEET_BOOT_RELOAD_TOKEN:reloadToken,...spec.watch===undefined?{}:{SEMIO_FLEET_CODE_WATCH:spec.watch}},stdio:["ignore","pipe","pipe"],windowsHide:true});
  const out=stampedWriterV1(text=>process.stdout.write(text)),err=stampedWriterV1(text=>process.stderr.write(text));
  proc.stdout?.on("data",chunk=>out.push(chunk));proc.stderr?.on("data",chunk=>err.push(chunk));proc.once("close",()=>{out.flush();err.flush();});
  const pid=proc.pid??0,kill=(why,beat,reason)=>{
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
    if(beat.phase==="run")ready=true;
    if(!stopping&&now-ownedBeatAt>limits.silentMs)kill("the watchdog of the daemon fell silent",beat,"silent");
    else if(!stopping&&beat.phase==="run"&&(beat.lagMs??0)>=limits.killMs)kill(`the event loop was blocked for ${Math.round((beat.lagMs??0)/1000)} s${beat.activity===undefined||beat.activity==="idle"?"":` in ${beat.activity}`}`,beat,"blocked");
   }
   if(!stopping&&!finished&&!directing&&now-directedAt>=envMs(environment,"SEMIO_FLEET_ENTRY_DIRECTIVE_MS",5000,50)){
    directedAt=now;directing=true;
    readDirective(root,limits.storeMs).then(found=>{
     if(found===undefined||stopping)return;
     if(found.verdict.kind==="due")begin(found.verdict.directive);
     else if(found.verdict.kind==="refused"&&!refusedSeen.has(found.digest)){refusedSeen.add(found.digest);void publish({version:1,originId:originOf(root)?.originId??"unknown",sequence:found.sequence,by:found.by,state:"refused",classification:"refused-directive",pid:process.pid,atMs:Date.now(),exitCode:null,forced:false,reason:found.verdict.why,message:directedMessageV1("refused",found.sequence,found.by,found.verdict.why)});}
    }).catch(()=>{}).finally(()=>{directing=false;});
   }
   if(!stopping&&!finished&&ready&&now-refreshAt>=envMs(environment,"SEMIO_FLEET_ENTRY_REFRESH_MS",60_000,50)){
    refreshAt=now;
    if(bootRefreshDueV1(context.entry)){refreshing=true;say("A newer boot program is installed: the daemon is stopped and this boot stage exits to be started again from it / Ein neueres Boot-Programm ist installiert: der Daemon wird beendet und diese Boot-Stufe endet, um daraus neu zu starten");stop();}
   }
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
   try{writeAtomic(handledFile(root),JSON.stringify({version:1,sequence:directive.sequence}));}catch{return;}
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
  const end=outcome=>{if(finished)return;finished=true;clearInterval(watch);clearTimeout(termTimer);signal.removeEventListener("abort",stop);rmSync(beatFile,{force:true});rmSync(readyFile,{force:true});done(outcome);};
  proc.on("error",error=>{end({kind:"early",code:1,reason:`could not start: ${error.message}`});});
  proc.on("exit",(code,name)=>{
   const status=code??(name===null?1:128+({SIGTERM:15,SIGINT:2,SIGKILL:9,SIGHUP:1}[name]??0)||1),uptime=Date.now()-startedAt;
   if(stopping&&directed!==undefined){void publish(outcomeOf(directed,"stopping",code,killed!=="")).finally(()=>{end({kind:"exit",code:75});});return;}
   if(stopping&&refreshing)return end({kind:"exit",code:75});
   if(stopping)return end(switching?{kind:"reload"}:{kind:"exit",code:killed===""?code??0:status});
   if(code===0){const receipt=readJson(readyFile);if(receipt?.pid===pid&&receipt.waiting===false&&receipt.reloadToken===reloadToken&&Object.keys(receipt).sort().join(",")==="pid,reloadToken,waiting")return end({kind:"reload"});}
   if(code===0||code===75)return end({kind:"exit",code});
   if(!ready||uptime<limits.earlyMs)return end({kind:"early",code:status,reason:killed===""?`exit ${status}`:killed,uptime});
   if(killed!=="")say(`The daemon was ended (${killed}) / Der Daemon wurde beendet (${killed})`);
   return end({kind:"exit",code:status,killed});
  });
 });
}

const nativeFileV1=entry=>join(entry,"native",process.platform==="win32"?"repo.exe":"repo");
const gateFileV1=entry=>join(entry,"native","gate.json");
const targetV1=()=>`${{darwin:"darwin",win32:"win32"}[process.platform]??"linux"}-${{arm64:"aarch64",x64:"x86_64",ia32:"x86"}[process.arch]??process.arch}`;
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

/** 🩺️ The self-check of a native binary: it runs `replica self-check` without the boot variables and must print `ok:true` before the limit; resolves to `undefined` when it passes, else to the reason. */
function selfCheckV1(file,limits,environment){
 return new Promise(done=>{
  const env={...environment};for(const name of ["SEMIO_FLEET_ENTRY","SEMIO_FLEET_ENTRY_DIR","SEMIO_FLEET_BOOT_ROOT"])delete env[name];
  let out="",finished=false,proc,timer;
  const finish=result=>{if(finished)return;finished=true;clearTimeout(timer);done(result);};
  try{proc=spawn(file,["replica","self-check","--boot-seconds",String(Math.max(1,Math.round(limits.gateMs/1500)))],{env,stdio:["ignore","pipe","ignore"]});}catch(error){return finish(`self-check could not start: ${text(error)}`);}
  timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(`self-check timed out after ${Math.round(limits.gateMs/1000)} s`);},limits.gateMs);
  proc.stdout.on("data",chunk=>{out+=chunk;});
  proc.on("error",error=>finish(`self-check could not start: ${error.message}`));
  proc.on("exit",code=>{
   const record=out.trim().split("\n").reverse().map(line=>{try{return JSON.parse(line);}catch{return undefined;}}).find(item=>item!==undefined);
   finish(code===0&&record?.ok===true?undefined:`self-check failed: ${record?.error??`exit ${code}`}`);
  });
 });
}

const writeGateV1=(entry,value)=>{try{writeAtomic(gateFileV1(entry),JSON.stringify({version:1,...value,atMs:Date.now()}));}catch{}};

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

/** 🩺️ The health gate of the native daemon: makes sure `native/repo` exists (fetched from the store when it is missing) and holds a self-check pass for exactly this binary in `native/gate.json`. A failed pass is not repeated for the same binary before `gateRetryMs`. Resolves to whether the native daemon may run. */
export async function gateNativeV1(entry,store,environment,limits,say=()=>{}){
 const file=nativeFileV1(entry),gate=readJson(gateFileV1(entry)),now=Date.now();
 let present=fileShaV1(file);
 if(present===undefined){
  if(gate?.ok===false&&gate.sha256===null&&now-gate.atMs<limits.gateRetryMs)return false;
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

function stateOf(entry,startedMs){
 let value={version:1,pid:process.pid,startedMs,bootVersion:bootVersionV1,phase:"starting",source:null,digest:null,base:null,reason:"",attempts:[],nextMs:null,wallMs:Date.now()};
 const write=()=>{try{writeAtomic(join(entry,"state.json"),JSON.stringify(value));}catch{}};
 return {get:()=>value,set:patch=>{value={...value,...patch,wallMs:Date.now()};write();},attempt:record=>{value={...value,attempts:[...value.attempts,{...record,atMs:Date.now()}].slice(-8),wallMs:Date.now()};write();}};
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
  state.attempt({source:spec.source,digest:spec.digest??null,outcome:outcome.kind==="exit"?`exit ${outcome.code}${outcome.killed?` (${outcome.killed})`:""}`:outcome.kind==="reload"?"graceful reload":`early: ${outcome.reason}`});
  return outcome;
 };
 const environment=context.environment??process.env;
 let native=nativeEngineV1(entry,root,environment);
 if(native===undefined&&engineWordV1(entry)==="auto"&&fileShaV1(nativeFileV1(entry))!==undefined&&await gateNativeV1(entry,context.storeRoot(),environment,limits,say))native=nativeEngineV1(entry,root,environment);
 if(native!==undefined){
  const first=await run({native,script:native.command,base:root,source:"worktree",reason:"",force:false});
  if(first.kind!=="early")return first;
  if(engineWordV1(entry)==="auto")writeGateV1(entry,{ok:false,sha256:fileShaV1(native.command)??null,reason:`the daemon did not start: ${first.reason}`});
  say(`The native daemon does not start (${first.reason}), the script daemon runs instead / Der native Daemon startet nicht (${first.reason}), stattdessen läuft der Skript-Daemon`);
 }
 const worktreeScript=supervisorOf(root,moduleRel);
 if(worktreeScript!==undefined){
  const first=await run({script:worktreeScript,base:root,source:"worktree",reason:"",force:false});
  if(first.kind!=="early")return first;
  rejected=first.code===71;why=first.reason;
  say(`The worktree code does not start (${first.reason}) / Der Code des Arbeitsverzeichnisses startet nicht (${first.reason})`);
 }else{why="the replica script is missing";say("The worktree has no replica script / Das Arbeitsverzeichnis hat kein Replica-Skript");}
 const reason=rejected?"the code on disk ran before and was superseded":`the worktree code does not start: ${why}`,tried=new Set();
 const goodDirectory=lastGoodDirectoryV1(entry),good=intact(goodDirectory);
 const fallback=async(directory,digest,source)=>{
  tried.add(digest);
  const script=supervisorOf(join(directory,"files"),moduleRel);
  if(script===undefined)return undefined;
  say(`Running the sealed code ${directory} until the worktree code starts again / Der versiegelte Code ${directory} läuft, bis der Code des Arbeitsverzeichnisses wieder startet`);
  const outcome=await run({script,base:join(directory,"files"),source,reason,force:false,watch:module,digest});
  if(outcome.kind!=="early")return outcome;
  refuse(entry,digest,now(),limits);
  return undefined;
 };
 if(good!==undefined){
  const finding={code:"worktree-code-fallback",digest:good.digest,reason:why,en:`The worktree code does not start (${why}); the last good code ${good.digest.slice(0,12)} runs, never an older sealed code, and the state is kept as it is`,de:`Der Code des Arbeitsverzeichnisses startet nicht (${why}); der zuletzt gute Code ${good.digest.slice(0,12)} läuft, nie ein älterer versiegelter Code, und der Zustand bleibt unverändert`};
  say(`${finding.en} / ${finding.de}`);
  const script=supervisorOf(join(goodDirectory,"files"),moduleRel);
  if(script!==undefined){
   tried.add(good.digest);
   const outcome=await run({script,base:join(goodDirectory,"files"),source:"last-good",reason,force:false,watch:module,digest:good.digest,finding});
   if(outcome.kind!=="early")return outcome;
  }
  state.set({reason:`${why}; the last good code does not start either, no older code is tried / ${why}; auch der zuletzt gute Code startet nicht, kein älterer Code wird versucht`,finding});
  return {kind:"none"};
 }
 for(const snapshot of snapshotsOf([join(root,".cache","f","code"),join(entry,"code")],entry,now())){
  if(signal.aborted)return {kind:"exit",code:143};
  if(intact(snapshot.directory)===undefined){say(`The sealed code ${snapshot.directory} is damaged and skipped / Der versiegelte Code ${snapshot.directory} ist beschädigt und wird übersprungen`);continue;}
  const outcome=await fallback(snapshot.directory,snapshot.digest,"snapshot");
  if(outcome!==undefined)return outcome;
 }
 const store=context.storeRoot();
 if(store!==undefined)for(const offer of await storeOffers(store,entry,limits,now())){
  if(signal.aborted)return {kind:"exit",code:143};
  if(tried.has(offer.digest))continue;
  const directory=await fetchOffer(entry,offer,limits);
  if(directory===undefined){say(`The code ${offer.digest.slice(0,12)} of the store could not be fetched or its hashes differ / Der Code ${offer.digest.slice(0,12)} des Stores konnte nicht geholt werden oder seine Hashes weichen ab`);continue;}
  const outcome=await fallback(directory,offer.digest,"store");
  if(outcome!==undefined){pruneSnapshots(entry,3);return outcome;}
 }
 if(rejected&&worktreeScript!==undefined){
  say("No sealed code starts either, running the worktree code after all / Auch kein versiegelter Code startet, der Code des Arbeitsverzeichnisses läuft trotzdem");
  const last=await run({script:worktreeScript,base:root,source:"worktree",reason:"",force:true});
  if(last.kind!=="early")return last;
 }
 state.set({reason:store===undefined&&!existsSync(join(root,".cache","f","machine.json"))?`${why}; the store is unknown`:why});
 return {kind:"none"};
}

/** 🥾️ The boot loop: it runs the daemon from the first code that starts, in this order, and never ends by itself. (1) The code of the worktree, as the child process of its supervisor file. (2) The newest sealed snapshot below `<worktree>/.cache/f/code` or `<entry>/code` that is intact (every file hash checked) and not refused. (3) A snapshot of `<store>/v1/bootstrap/code/<digest>/`, ranked by fresh attestations, fetched with a per-file sha256 check into `<entry>/code`. (4) The worktree code once more, forced, when it was refused only as a revert. A start that ends early (not ready or under `earlyMs`) with an error moves on to the next code and refuses a failing snapshot for `refuseMs`; a verified graceful reload starts a new worker under the same boot owner. Unmarked exit 0, exit 75 and actual stop end the owner, while a late crash is restarted with bounded delay. With nothing runnable the loop writes `state.json` (phase `exhausted`, reasons, attempts, the next try) and polls again after a doubling backoff. A missing worktree is the phase `waiting`. `context`: `entry`, `worktree`, `moduleRel`, `storeRoot` (function), `environment`, `limits`, `args`, `say`. */
export async function runBootV1(context,signal){
 const startedMs=Date.now(),state=stateOf(context.entry,startedMs),full={...context,root:context.worktree,signal,state,upgrade:{ready:false,running:false,at:0}};
 attachFixedImagesInBackgroundV1(context.worktree);
 void confirmDirected(context.worktree,context.limits.storeMs);
 const beat=setInterval(()=>{state.set({});},10_000);beat.unref?.();
 try{
  let wait=context.limits.backoffMs,crashes=[];
  for(;;){
   if(signal.aborted)return 143;
   const result=await cycle(full);
   if(result.kind==="reload"){
    const delay=context.limits.backoffMs;
    state.set({phase:"starting",reason:"daemon requested a graceful reload",nextMs:Date.now()+delay});
    context.say("The daemon requested a graceful reload and will restart inside the running boot stage / Der Daemon hat ein geordnetes Neuladen angefordert und startet innerhalb der laufenden Boot-Stufe neu");
    await pause(delay,signal);
    continue;
   }
   if(result.kind==="exit"){
    if(result.code===0||result.code===75||signal.aborted)return result.code;
    const now=Date.now();
    crashes=[...crashes.filter(at=>now-at<600_000),now];
    const delay=Math.min(context.limits.backoffMs*2**(crashes.length-1),context.limits.backoffMaxMs);
    state.set({phase:"starting",reason:`daemon exit ${result.code}`,nextMs:now+delay});
    context.say(`The daemon ended with ${result.code}; the boot stage starts it again in ${Math.round(delay/1000)} s, the service manager sees no exit / Der Daemon endete mit ${result.code}; die Boot-Stufe startet ihn in ${Math.round(delay/1000)} s neu, der Dienstverwalter sieht kein Ende`);
    await pause(delay,signal);
    continue;
   }
   if(signal.aborted)return 143;
   const waiting=state.get().phase==="waiting"&&!existsSync(context.worktree);
   state.set({phase:waiting?"waiting":"exhausted",nextMs:Date.now()+wait});
   context.say(`${waiting?"Waiting for the worktree":"No replica code starts"}, trying again in ${Math.round(wait/1000)} s / ${waiting?"Warten auf das Arbeitsverzeichnis":"Kein Replica-Code startet"}, nächster Versuch in ${Math.round(wait/1000)} s`);
   await pause(wait,signal);
   wait=Math.min(wait*2,context.limits.backoffMaxMs);
  }
 }finally{clearInterval(beat);}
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

/** ⚖️ The factor (1 to 10) by which the self-test bounds grow on a loaded machine: the one-minute load average per core, rounded up. A start that needs three seconds on an idle machine needs more on one that runs a fleet of builds, and the self-test must judge the program, not the load. */
export function selfTestScaleV1(load=loadavg()[0],cores=cpus().length){return Math.min(10,Math.max(1,Math.ceil(load/Math.max(1,cores))));}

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
   while(!existsSync(join(root,"ran.txt"))&&Date.now()<end)await new Promise(done=>setTimeout(done,20));
   const ranWhere=existsSync(join(root,"ran.txt"))?readFileSync(join(root,"ran.txt"),"utf8"):"";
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
 const {entry,worktree,store=null,moduleRel=moduleRelativeV1,takeOver=false,from=dirname(fileURLToPath(import.meta.url))}=options,now=options.now??Date.now();
 const sources={};
 for(const name of readdirSync(from).sort()){const target=installedNames[extname(name)];if(target!==undefined&&!(target in sources))sources[target]=readFileSync(join(from,name));}
 if(Object.keys(sources).length!==3)return {action:"refused-incomplete",version:bootVersionV1,reason:`the source ${from} lacks one of boot.mjs, boot.sh, boot.ps1`};
 if(sha(sources["boot.mjs"])!==sha(readFileSync(fileURLToPath(import.meta.url))))return {action:"refused-incomplete",version:bootVersionV1,reason:"the program that installs is not the one of the source directory"};
 const manifest=readJson(join(entry,"entry.json")),problems=manifest===undefined?["no manifest"]:verifyV1(entry),hashes=Object.fromEntries(Object.entries(sources).map(([name,data])=>[name,{sha256:sha(data),bytes:data.length}]));
 const metadata=()=>({worktree,module:moduleRel,store});
 if(manifest!==undefined){
  if(!takeOver&&typeof manifest.worktree==="string"&&resolve(manifest.worktree)!==resolve(worktree)&&existsSync(join(manifest.worktree,".cache","f","machine.json")))return {action:"refused-foreign",version:bootVersionV1,reason:`the boot program belongs to the worktree ${manifest.worktree}`};
  if(manifest.bootVersion>bootVersionV1)return {action:"refused-downgrade",version:bootVersionV1,installed:manifest.bootVersion};
  if(manifest.bootVersion===bootVersionV1&&problems.length===0){
   const identical=Object.entries(hashes).every(([name,item])=>manifest.files?.[name]?.sha256===item.sha256);
   if(!identical)return {action:"refused-same-version",version:bootVersionV1,reason:"the source differs from the installed program of the same version, raise bootVersionV1"};
   const changed=JSON.stringify(metadata())!==JSON.stringify({worktree:manifest.worktree,module:manifest.module,store:manifest.store});
   if(changed){writeAtomic(join(entry,"worktree"),`${worktree}\n`);writeAtomic(join(entry,"entry.json"),JSON.stringify({...manifest,...metadata(),installedMs:now}));}
   return {action:"current",version:bootVersionV1,changed};
  }
 }
 const failure=await selfTestV1();
 if(failure!==undefined)return {action:"refused-selftest",version:bootVersionV1,reason:failure};
 mkdirSync(entry,{recursive:true});
 const temporary=join(entry,`.tmp-${randomBytes(6).toString("hex")}`);
 try{
  mkdirSync(temporary,{recursive:true});
  for(const [name,data] of Object.entries(sources)){writeFileSync(join(temporary,name),data);if(name==="boot.sh")chmodSync(join(temporary,name),0o755);if(sha(readFileSync(join(temporary,name)))!==hashes[name].sha256)throw Error(`${name} was not written completely`);}
  const previous=existsSync(join(entry,"boot.mjs"))&&manifest?.files?.["boot.mjs"]!==undefined&&sha(readFileSync(join(entry,"boot.mjs")))===manifest.files["boot.mjs"].sha256?readFileSync(join(entry,"boot.mjs")):undefined;
  if(previous!==undefined)writeAtomic(join(entry,"boot.prev.mjs"),previous);
  for(const name of ["boot.sh","boot.ps1","boot.mjs"])renameSync(join(temporary,name),join(entry,name));
  writeAtomic(join(entry,"worktree"),`${worktree}\n`);
  writeAtomic(join(entry,"entry.json"),JSON.stringify({version:1,bootVersion:bootVersionV1,files:hashes,...previous===undefined?{}:{previous:{sha256:sha(previous)}},...metadata(),installedMs:now}));
  return {action:"installed",version:bootVersionV1};
 }finally{rmSync(temporary,{recursive:true,force:true});}
}

function option(argv,name){const index=argv.indexOf(`--${name}`);return index<0?undefined:argv[index+1];}

async function main(argv){
 const [command="run"]=argv,environment=process.env,entry=entryDirectoryV1(environment);
 if(command==="self-test"){const failure=await selfTestV1();process.stdout.write(failure===undefined?`boot-self-test-ok ${bootVersionV1}\n`:`boot-self-test-failed ${failure}\n`);return failure===undefined?0:1;}
 if(command==="verify"){const problems=verifyV1(entry);process.stdout.write(`${JSON.stringify({ok:problems.length===0,problems})}\n`);return problems.length===0?0:1;}
 if(command==="state"){process.stdout.write(`${JSON.stringify(readJson(join(entry,"state.json"))??null)}\n`);return 0;}
 if(command==="install"){
  const worktree=option(argv,"worktree");
  if(worktree===undefined){process.stderr.write("install needs --worktree <path>\n");return 2;}
  const result=await installV1({entry,worktree:resolve(worktree),store:option(argv,"store")??null,moduleRel:option(argv,"module")??moduleRelativeV1,takeOver:argv.includes("--take-over")});
  process.stdout.write(`${JSON.stringify(result)}\n`);
  return result.action==="installed"||result.action==="current"?0:3;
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
 setTimeout(()=>{process.exit(process.exitCode);},3000).unref();
}
