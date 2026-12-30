import {spawn,spawnSync} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {copyFileSync,existsSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync,mkdirSync} from "node:fs";
import {mkdir,readdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve,sep} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {isMainThread,Worker,workerData} from "node:worker_threads";

type Check=(root:string,signal?:AbortSignal)=>Promise<{ok:boolean;error:string|null}>;
type Reject=(root:string,digest:string)=>Promise<string|null>;
type Digest=(root:string)=>Promise<string>;
type Sink=(line:string)=>void;
type Context=Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal;write:Sink;notice:Sink;readStdin?:()=>Promise<string>}>;
type Run=(args:readonly string[],context:Context)=>Promise<{exitCode:number}>;
type Seal=Readonly<{digest:string;createdMs:number;files:readonly Readonly<{path:string;bytes:number;sha256:string}>[]}>;
type Snapshot=Readonly<{digest:string;createdMs:number;directory:string}>;
type Offer=Snapshot&Readonly<{healthy:number;pinned:boolean}>;
const provenOriginsV1=2;
type Outcome=Readonly<{kind:"exit";code:number}>|Readonly<{kind:"early";code:number;reason:string}>;
type Attempt1=Outcome|Readonly<{kind:"respawn"}>;
type Watch=Readonly<{shared:SharedArrayBuffer;beat:string;health:string;parent:number;parentStart:ProcessStartReadV1;startedMs:number;base:string;source:string;blockMs:number;beatMs:number}>;
type Beat=Readonly<{turns?:number;pid?:number;wallMs?:number;phase?:string;lagMs?:number;activity?:string;longestMs?:number;longestActivity?:string;memory?:unknown}>;

/** 📐️ The limits of the boot stage in milliseconds: a start counts as early while it has not reached its ready state or ran for less than `earlyMs`; a daemon that is not ready after `readyMs` is killed; a block of the event loop is recorded as a failure after `blockMs` and ends the process after `killMs` (120 s) once the daemon runs (the boot and open phases are bounded by `readyMs` instead), with a `loop-blocked-restart` record and a stack sample taken first; a stopping daemon gets `graceMs` before it is killed; the watchdog writes its beat every `beatMs`; fetching from the store gives up after `storeMs`. `SEMIO_FLEET_BOOT_<NAME>` overrides each one (`EARLY_MS`, `READY_MS`, `BLOCK_MS`, `KILL_MS`, `GRACE_MS`, `BEAT_MS`, `STORE_MS`). */
export type BootLimitsV1=Readonly<{earlyMs:number;readyMs:number;blockMs:number;killMs:number;graceMs:number;beatMs:number;storeMs:number;stallMs:number}>;

/** 🧭️ Where the module lives below the repository root; the stable default of every worktree. */
export const bootModuleRelativeV1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";

const phases=["boot","open","run"] as const;
const activities=["idle","open","follow","publish","walk","hot","sweep","file","attest","sidecars","health","tend","maintain","compact","git","drift","hash","journal","persist","settle"] as const;
const restartFile=(root:string):string=>join(bootDirectory(root),"loop-blocked-restart.json");
const sha=(data:Uint8Array|string):string=>createHash("sha256").update(data).digest("hex");
const text=(error:unknown):string=>error instanceof Error?error.message:String(error);
const bootDirectory=(root:string):string=>join(root,".cache","f","boot");
const codeDirectory=(root:string):string=>join(root,".cache","f","k");
const snapshotKeyCharacters=12;
const snapshotDirectory=(root:string,digest:string):string=>join(codeDirectory(root),digest.slice(0,snapshotKeyCharacters));
const readJson=(file:string):unknown=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const writeAtomic=(file:string,body:string):void=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;try{writeFileSync(temporary,body);renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}};
type ProcessStartReadV1=number|"gone"|"unknown";
const MONTHS=["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];

/** 💤️ Sleeps `milliseconds` (infinite: until the abort or the wake) and resolves early, never rejecting, on the abort of `signal` or the wake `arm` receives, removing the timer and the abort listener on every path: a self-contained twin of `sleepUnlessAborted`, because this file is copied alone to `.cache/f/boot/stage.ts` and may import only Node built-ins; `🧪️tests/💤️sleeps.ts` plays the shared rows on both.
 * @see ../../../../../../🔨️modules/⏳️async/🔔️event-wait/🟦️.ts */
export function bootSleepV1(milliseconds:number,signal?:AbortSignal,arm?:(wake:()=>void)=>void):Promise<void>{
 return new Promise<void>(done=>{
  if(signal?.aborted)return done();
  let timer:ReturnType<typeof setTimeout>|undefined;
  const finish=():void=>{if(timer!==undefined)clearTimeout(timer);timer=undefined;signal?.removeEventListener("abort",finish);done();};
  if(Number.isFinite(milliseconds))timer=setTimeout(finish,Math.max(0,milliseconds));
  signal?.addEventListener("abort",finish,{once:true});
  arm?.(finish);
 });
}

/** 🕰️ The creation time of one process, `gone` or `unknown`: a self-contained twin of `readProcessStartV1` because this file is copied alone to `.cache/f/boot/stage.ts` and may import nothing outside Node built-ins (the identity module would not resolve from there); the twin is kept in step by `🧪️tests/🛟️boot.ts`.
 * @see ../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts */
function readProcessStartV1(pid:number):ProcessStartReadV1{
 if(!Number.isInteger(pid)||pid<1)return "gone";
 try{
  if(process.platform==="win32"){
   const run=spawnSync("powershell.exe",["-NoProfile","-NonInteractive","-Command",`$p = Get-CimInstance Win32_Process -Filter 'ProcessId=${pid}'; if ($null -eq $p -or $null -eq $p.CreationDate) { 'gone' } else { ([DateTimeOffset]$p.CreationDate).ToUnixTimeMilliseconds() }`],{encoding:"utf8",windowsHide:true,timeout:15000});
   if(run.status!==0)return "unknown";
   const text=String(run.stdout).trim(),value=Number(text);
   return text==="gone"?"gone":Number.isFinite(value)&&value>0?value:"unknown";
  }
  const run=spawnSync("ps",["-p",String(pid),"-o","lstart="],{encoding:"utf8",timeout:15000,env:{...process.env,LC_ALL:"C",TZ:"UTC0"}});
  if(run.error!==undefined||run.status===null)return "unknown";
  for(const line of String(run.stdout).split("\n")){
   const found=/^\s*[A-Za-z]{3}\s+([A-Za-z]{3})\s+(\d{1,2})\s+(\d{2}):(\d{2}):(\d{2})\s+(\d{4})\s*$/u.exec(line),month=found===null?-1:MONTHS.indexOf(found[1]!);
   if(found!==null&&month>=0)return Date.UTC(Number(found[6]),month,Number(found[2]),Number(found[3]),Number(found[4]),Number(found[5]));
  }
  return run.status===1&&String(run.stderr).trim()===""?"gone":"unknown";
 }catch{return "unknown";}
}
let own:{pid:number;startMs:number}|undefined;
/** 🪪️ The identity this process records in its beat: its creation time as the operating system reports it, else the instant the runtime started. */
function ownProcessIdentityV1():{pid:number;startMs:number}{
 if(own!==undefined&&own.pid===process.pid)return own;
 const read=readProcessStartV1(process.pid);
 own={pid:process.pid,startMs:typeof read==="number"?read:Math.round(Date.now()-process.uptime()*1000)};
 return own;
}
const parentLives=(pid:number,start:ProcessStartReadV1):boolean=>{
 if(start==="gone")return false;
 const now=readProcessStartV1(pid);
 return now==="gone"?false:now==="unknown"||start==="unknown"?true:Math.abs(now-start)<=3000;
};
const processAlive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const identityCheckMilliseconds=30_000;
const timed=<T>(work:Promise<T>,milliseconds:number):Promise<T>=>new Promise<T>((done,fail)=>{const timer=setTimeout(()=>{fail(Error(`store did not answer within ${milliseconds} ms`));},milliseconds);work.then(value=>{clearTimeout(timer);done(value);},error=>{clearTimeout(timer);fail(error);});});

const directedFile=(root:string):string=>join(bootDirectory(root),"directed-restart.json");
const handledFile=(root:string):string=>join(bootDirectory(root),"directed-handled.json");
/** 🧭️ The marker of a receive-only restart (`mode` `rebaseline` of an order): written by the stage before it stops the daemon, read and removed by the replica once it re-read the mesh tree (`rebaselineVerdictV1` of `../../🎣️tiers/🟦️.ts`).
 * @see ../🧬️schema/🔣️.json `SupervisorDirective` */
const rebaselineFile=(root:string):string=>join(bootDirectory(root),"rebaseline.json");
const adoptStoreFile=(root:string):string=>join(bootDirectory(root),"adopt-store.json");
const directivePollMs=(environment:Readonly<Record<string,string|undefined>>):number=>{const value=Number(environment.SEMIO_FLEET_BOOT_DIRECTIVE_MS);return Number.isFinite(value)&&value>=50?value:5000;};

/** 🛰️ One order to the boot stage of one origin: stop the daemon gracefully (SIGTERM, `drainMs` before the kill) and respawn it from the code of the worktree. The file `supervisor-restart.json` of the origin folder in the store holds at most one; `sequence` only grows, the stage runs a sequence once (it records it in `.cache/f/boot/directed-handled.json` before it stops the daemon) and ignores every sequence it handled. The stage reads this one file itself, so the order works while the daemon, its store guard and its attester are latched.
 * @see ../🧬️schema/🔣️.json `SupervisorDirective` */
export type DirectiveV1=Readonly<{version:1;originId:string;by:string;sequence:number;wallMs:number;reason:string;drainMs?:number;mode?:"restart"|"rebaseline"|"adopt-store"}>;
/** 🧾️ The outcome of one order: `stopping` (the stage ended the daemon, `exitCode` is the daemon's own), `restarted` (the new stage process is up), `refused` (the file was not an order for this origin). Its classification is never a watchdog kill: no `loop-blocked-restart.json` is written, so no code digest is refused for it.
 * @see ../🧬️schema/🔣️.json `DirectedOutcome` */
export type DirectedOutcomeV1=Readonly<{version:1;originId:string;sequence:number;by:string;state:"stopping"|"restarted"|"refused";classification:"directed-restart"|"refused-directive";pid:number;atMs:number;exitCode:number|null;forced:boolean;reason:string;message:Readonly<{en:string;de:string}>}>;
export type DirectiveVerdictV1=Readonly<{kind:"idle"}>|Readonly<{kind:"due";directive:DirectiveV1}>|Readonly<{kind:"refused";why:"shape"|"origin"}>;
const directiveKeys=["version","originId","by","sequence","wallMs","reason","drainMs","mode"];

/** 🔎️ The verdict on the content of an order file: `idle` when there is none or its sequence was handled, `refused` when it is no closed order (`shape`) or belongs to another origin (`origin`), else `due`. Pure; the Rust twin plays the same fixture.
 * @see ../🧪️tests/🧫️fixtures/🔣️.json `directive` */
export function directiveVerdictV1(value:unknown,originId:string,handled:number):DirectiveVerdictV1{
 if(value===undefined)return {kind:"idle"};
 if(typeof value!=="object"||value===null||Array.isArray(value))return {kind:"refused",why:"shape"};
 const found=value as Record<string,unknown>,count=(item:unknown,low:number,high:number):boolean=>typeof item==="number"&&Number.isInteger(item)&&item>=low&&item<=high;
 if(Object.keys(found).some(key=>!directiveKeys.includes(key))||found.version!==1||typeof found.originId!=="string"||typeof found.by!=="string"||!/^[A-Za-z0-9._-]{1,64}$/u.test(found.by)||!count(found.sequence,1,Number.MAX_SAFE_INTEGER)||!count(found.wallMs,0,Number.MAX_SAFE_INTEGER)||typeof found.reason!=="string"||found.reason.length>500||(found.drainMs!==undefined&&!count(found.drainMs,1000,300_000))||(found.mode!==undefined&&found.mode!=="restart"&&found.mode!=="rebaseline"&&found.mode!=="adopt-store"))return {kind:"refused",why:"shape"};
 if(found.originId!==originId)return {kind:"refused",why:"origin"};
 return (found.sequence as number)<=handled?{kind:"idle"}:{kind:"due",directive:found as unknown as DirectiveV1};
}

/** 🗣️ The bilingual words of one outcome. */
export function directedMessageV1(state:DirectedOutcomeV1["state"],sequence:number,by:string,why?:string):Readonly<{en:string;de:string}>{
 if(state==="refused")return {en:`The boot stage ignores the order of ${by}: ${why==="origin"?"it names another origin":"it is not a closed order"}`,de:`Die Boot-Stufe ignoriert den Auftrag von ${by}: ${why==="origin"?"er nennt einen anderen Ursprung":"er ist kein geschlossener Auftrag"}`};
 if(state==="restarted")return {en:`The boot stage restarted after the directed restart ${sequence} of ${by}`,de:`Die Boot-Stufe wurde nach dem angewiesenen Neustart ${sequence} von ${by} neu gestartet`};
 return {en:`The boot stage stopped the daemon on the directed restart ${sequence} of ${by} and exits for its respawn (not a watchdog kill)`,de:`Die Boot-Stufe hat den Daemon auf den angewiesenen Neustart ${sequence} von ${by} beendet und beendet sich für den Neustart (kein Wächter-Abschuss)`};
}

const originOf=(root:string):Readonly<{originId:string;store:string}>|undefined=>{const machine=readJson(join(root,".cache","f","machine.json")) as {originId?:unknown;storeRoot?:unknown}|undefined;return typeof machine?.originId==="string"&&typeof machine.storeRoot==="string"?{originId:machine.originId,store:machine.storeRoot}:undefined;};
const handledSequence=(root:string):number=>{const value=readJson(handledFile(root)) as {sequence?:unknown}|undefined;return typeof value?.sequence==="number"&&Number.isInteger(value.sequence)&&value.sequence>=0?value.sequence:0;};

/** 📣️ Records one outcome locally (`.cache/f/boot/directed-restart.json`) and publishes it into the origin folder of the store (`supervisor-outcome.json`), bounded by `storeMs`; never throws. */
async function publishDirected(root:string,outcome:DirectedOutcomeV1,storeMs:number):Promise<void>{
 const body=JSON.stringify(outcome);
 try{writeAtomic(directedFile(root),body);}catch{}
 const where=originOf(root);
 if(where===undefined)return;
 try{
  const directory=join(where.store,"v1","origins",where.originId),temporary=join(directory,`.supervisor-outcome.${process.pid}.${randomBytes(4).toString("hex")}.tmp`);
  await timed((async()=>{try{await writeFile(temporary,body);await rename(temporary,join(directory,"supervisor-outcome.json"));}catch(error){await rm(temporary,{force:true}).catch(()=>{});throw error;}})(),storeMs);
 }catch{}
}

async function readDirective(root:string,storeMs:number):Promise<Readonly<{verdict:DirectiveVerdictV1;digest:string;by:string;sequence:number}>|undefined>{
 const where=originOf(root);
 if(where===undefined)return undefined;
 let raw:string;
 try{raw=await timed(readFile(join(where.store,"v1","origins",where.originId,"supervisor-restart.json"),"utf8"),storeMs);}catch{return undefined;}
 let value:unknown=null;
 try{value=JSON.parse(raw);}catch{}
 const verdict=directiveVerdictV1(value,where.originId,handledSequence(root)),found=(typeof value==="object"&&value!==null?value:{}) as {by?:unknown;sequence?:unknown};
 return {verdict,digest:sha(raw),by:typeof found.by==="string"&&/^[A-Za-z0-9._-]{1,64}$/u.test(found.by)?found.by:"unknown",sequence:typeof found.sequence==="number"&&Number.isInteger(found.sequence)?found.sequence:0};
}

async function confirmDirected(root:string,storeMs:number):Promise<void>{
 const earlier=readJson(directedFile(root)) as DirectedOutcomeV1|undefined;
 if(earlier?.state!=="stopping"||earlier.pid===process.pid)return;
 await publishDirected(root,{...earlier,state:"restarted",pid:process.pid,atMs:Date.now(),message:directedMessageV1("restarted",earlier.sequence,earlier.by)},storeMs);
}

/** ⏱️ Reads the limits from the environment. */
export function bootLimitsV1(environment:Readonly<Record<string,string|undefined>>):BootLimitsV1{
 const number=(name:string,fallback:number):number=>{const raw=environment[`SEMIO_FLEET_BOOT_${name}`],value=raw===undefined||raw===""?NaN:Number(raw);return Number.isFinite(value)&&value>=0?value:fallback;};
 return {earlyMs:number("EARLY_MS",60_000),readyMs:number("READY_MS",900_000),blockMs:number("BLOCK_MS",60_000),killMs:number("KILL_MS",120_000),graceMs:number("GRACE_MS",20_000),beatMs:number("BEAT_MS",1000),storeMs:number("STORE_MS",20_000),stallMs:number("STALL_MS",300_000)};
}

function refusedOf(root:string):Set<string>{
 const value=readJson(join(codeDirectory(root),"history.json")) as {refused?:unknown}|undefined;
 return new Set(Array.isArray(value?.refused)?value.refused.filter((item):item is string=>typeof item==="string"):[]);
}

function refuse(root:string,digest:string):void{
 const file=join(codeDirectory(root),"history.json"),value=readJson(file) as {runs?:unknown;refused?:unknown}|undefined,refused=[...refusedOf(root)];
 if(refused.includes(digest))return;
 try{writeAtomic(file,JSON.stringify({version:1,runs:Array.isArray(value?.runs)?value.runs:[],refused:[...refused,digest].slice(-64)}));}catch{}
}

/** 🛡️ Reads the seal of a snapshot and hashes its files one by one on the libuv pool, so a slow filesystem never holds the loop; the signal ends it between files (undefined when damaged or cancelled). */
async function intact(directory:string,signal?:AbortSignal):Promise<Seal|undefined>{
 try{
  const seal=JSON.parse(await readFile(join(directory,"sealed.json"),"utf8")) as Seal;
  if(!Array.isArray(seal.files)||seal.files.length===0)return undefined;
  for(const file of seal.files){
   signal?.throwIfAborted();
   if(sha(await readFile(join(directory,"files",...file.path.split("/"))))!==file.sha256)return undefined;
  }
  return seal;
 }catch{return undefined;}
}

/** 📚️ Lists the sealed snapshots of the worktree, newest first, with asynchronous reads and a stop between entries. */
async function snapshotsOf(root:string,signal?:AbortSignal):Promise<Snapshot[]>{
 const base=codeDirectory(root),refused=refusedOf(root),found:Snapshot[]=[];
 try{for(const entry of await readdir(base,{withFileTypes:true})){
  signal?.throwIfAborted();
  if(!entry.isDirectory()||!new RegExp(`^[0-9a-f]{${snapshotKeyCharacters}}$`,"u").test(entry.name))continue;
  const seal=await readFile(join(base,entry.name,"sealed.json"),"utf8").then(text=>JSON.parse(text) as {digest?:unknown;createdMs?:unknown}).catch(()=>undefined);
  if(seal!==undefined&&typeof seal.digest==="string"&&/^[0-9a-f]{64}$/u.test(seal.digest)&&seal.digest.startsWith(entry.name)&&!refused.has(seal.digest))found.push({digest:seal.digest,createdMs:Number(seal.createdMs)||0,directory:join(base,entry.name)});
 }}catch{}
 return found.sort((left,right)=>right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
}

export {intact as intactSnapshotV1,snapshotsOf as snapshotsOfV1};

/** 🧭️ One step of a code source plan: the sealed snapshot of this machine or the generation of the store with `digest`. */
export type CodeSourceStepV1=Readonly<{source:"snapshot"|"store";digest:string}>;

/** 🌿️ Whether a store generation is green: pinned by the event pins of the store or attested by at least `provenOriginsV1` origins within the attest window. */
export const greenOfferV1=(offer:Readonly<{healthy:number;pinned:boolean}>):boolean=>offer.pinned||offer.healthy>=provenOriginsV1;

/** 🧭️ The order in which a boot stage whose worktree code fails its self-check tries code: (1) the green store generations sealed after the newest local snapshot (pinned first, then more attestations, then newer, then digest), (2) the intact local snapshots newest first, (3) every other store offer by attestations, age, digest. A lagging machine thereby moves to the newest green generation of the store instead of the old code it ran before. Pure; the Rust twin and the Python oracle play the same fixture.
 * @see ../🧪️tests/🧫️fixtures/🔣️.json `codeSource` */
export function codeSourcePlanV1(locals:readonly Readonly<{digest:string;createdMs:number}>[],offers:readonly Readonly<{digest:string;createdMs:number;healthy:number;pinned:boolean}>[]):CodeSourceStepV1[]{
 const newest=locals.reduce((most,item)=>Math.max(most,item.createdMs),-1),byDigest=(left:{digest:string},right:{digest:string}):number=>left.digest<right.digest?-1:left.digest>right.digest?1:0;
 const first=offers.filter(offer=>greenOfferV1(offer)&&offer.createdMs>newest).sort((left,right)=>Number(right.pinned)-Number(left.pinned)||right.healthy-left.healthy||right.createdMs-left.createdMs||byDigest(left,right)),taken=new Set(first.map(offer=>offer.digest));
 const rest=offers.filter(offer=>!taken.has(offer.digest)).sort((left,right)=>right.healthy-left.healthy||right.createdMs-left.createdMs||byDigest(left,right));
 return [...first.map(offer=>({source:"store" as const,digest:offer.digest})),...[...locals].sort((left,right)=>right.createdMs-left.createdMs||byDigest(left,right)).map(item=>({source:"snapshot" as const,digest:item.digest})),...rest.map(offer=>({source:"store" as const,digest:offer.digest}))];
}

async function storeOffers(root:string,limits:BootLimitsV1,now:number):Promise<Readonly<{store:string;offers:Offer[]}>|undefined>{
 const machine=readJson(join(root,".cache","f","machine.json")) as {storeRoot?:unknown}|undefined;
 if(typeof machine?.storeRoot!=="string")return undefined;
 const store=machine.storeRoot,refused=refusedOf(root);
 try{
  const names=(await timed(readdir(join(store,"v1","bootstrap","code")),limits.storeMs)).filter(name=>/^[0-9a-f]{64}$/u.test(name)&&!refused.has(name)),offers:Offer[]=[],attested=new Map<string,number>();
  for(const origin of await timed(readdir(join(store,"v1","origins")),limits.storeMs).catch(()=>[] as string[])){
   try{const value=JSON.parse(await timed(readFile(join(store,"v1","origins",origin,"attest.json"),"utf8"),limits.storeMs)) as {code?:unknown;wallMs?:unknown};if(typeof value.code==="string"&&typeof value.wallMs==="number"&&now-value.wallMs<600_000)attested.set(value.code,(attested.get(value.code)??0)+1);}catch{}
  }
  const pins=readJson(join(store,"v1","bootstrap","event-pins.json")) as {pins?:Record<string,unknown>}|undefined,top=Object.keys(pins?.pins??{}).filter(key=>/^[0-9]+$/u.test(key)).map(Number).sort((left,right)=>right-left)[0],pinned=top===undefined?undefined:pins?.pins?.[String(top)];
  for(const name of names){
   try{const seal=JSON.parse(await timed(readFile(join(store,"v1","bootstrap","code",name,"sealed.json"),"utf8"),limits.storeMs)) as Seal;if(seal.digest===name)offers.push({digest:name,createdMs:Number(seal.createdMs)||0,directory:join(store,"v1","bootstrap","code",name),healthy:attested.get(name)??0,pinned:pinned===name});}catch{}
  }
  return {store,offers};
 }catch{return undefined;}
}

async function install(root:string,offer:Snapshot,limits:BootLimitsV1,signal?:AbortSignal):Promise<string|undefined>{
 const target=snapshotDirectory(root,offer.digest);
 if(await intact(target,signal)!==undefined)return target;
 const temporary=join(codeDirectory(root),`.tmp-${randomBytes(8).toString("hex")}`);
 try{
  const sealText=await timed(readFile(join(offer.directory,"sealed.json"),"utf8"),limits.storeMs),seal=JSON.parse(sealText) as Seal;
  if(seal.digest!==offer.digest||!Array.isArray(seal.files)||seal.files.length===0)throw Error("bad seal");
  for(const file of seal.files){
   if(file.path.split("/").some((part:string)=>part===".."||part===""))throw Error(`bad path ${file.path}`);
   const data=await timed(readFile(join(offer.directory,"files",...file.path.split("/"))),limits.storeMs);
   if(data.length!==file.bytes||sha(data)!==file.sha256)throw Error(`changed ${file.path}`);
   const destination=join(temporary,"files",...file.path.split("/"));
   await mkdir(dirname(destination),{recursive:true});await writeFile(destination,data);
  }
  await writeFile(join(temporary,"sealed.json"),sealText);
  await rm(target,{recursive:true,force:true});
  await rename(temporary,target);
  return target;
 }catch{await rm(temporary,{recursive:true,force:true}).catch(()=>{});return undefined;}
}

const phaseIndex=(shared:Float64Array,phase:"boot"|"open"|"run"):void=>{shared[1]=phases.indexOf(phase);};

function watchdogLoop(config:Watch):void{
 const shared=new Float64Array(config.shared);
 let blocked=false,longest=0,longestActivity="idle";
 const record=():void=>{
  try{
   const value=JSON.parse(readFileSync(config.health,"utf8")) as {failures?:{kind:string;count:number;lastMs:number}[]};
   const failures=Array.isArray(value.failures)?value.failures:[],previous=failures.find(item=>item.kind==="loop-blocked");
   writeAtomic(config.health,JSON.stringify({...value,failures:[...failures.filter(item=>item.kind!=="loop-blocked"),{kind:"loop-blocked",count:(previous?.count??0)+1,lastMs:Date.now()}].slice(-8)}));
  }catch{}
 };
 let identityAt=Date.now();
 const tick=():void=>{
  const now=Date.now(),lag=Math.max(0,now-shared[0]!),activity=activities[shared[2]!]??"idle";
  if(lag>longest){longest=lag;longestActivity=activity;}
  const present=processAlive(config.parent),verify=present&&now-identityAt>=identityCheckMilliseconds;
  if(verify)identityAt=now;
  if(!present||(verify&&!parentLives(config.parent,config.parentStart)))process.kill(process.pid,"SIGKILL");
  try{writeAtomic(config.beat,JSON.stringify({version:1,...ownProcessIdentityV1(),parent:config.parent,startedMs:config.startedMs,wallMs:now,phase:phases[shared[1]!]??"boot",base:config.base,source:config.source,lagMs:lag,activity,turns:Math.round(shared[7]!),longestMs:Math.round(longest),longestActivity,...shared[6]!>0?{memory:{footprintMegabytes:shared[3]!,heapMegabytes:shared[4]!,residentMegabytes:shared[5]!,budgetMegabytes:shared[6]!}}:{}}));}catch{}
  if(lag>=config.blockMs&&!blocked){blocked=true;record();}
  else if(lag<2000)blocked=false;
 };
 setInterval(tick,config.beatMs);
 tick();
}

if(!isMainThread&&(workerData as {semioBoot?:Watch}|null)?.semioBoot!==undefined)watchdogLoop((workerData as {semioBoot:Watch}).semioBoot);

type Dog=Readonly<{phase:(phase:"boot"|"open"|"run")=>void}>;

function startWatchdog(root:string,base:string,source:string,limits:BootLimitsV1):Dog{
 const shared=new SharedArrayBuffer(64),view=new Float64Array(shared),record=Symbol.for("semio.fleet.blocked");
 view[0]=Date.now();
 const holder=globalThis as unknown as Record<symbol,unknown>,earlier=readJson(restartFile(root)) as {count?:unknown;wallMs?:unknown;activity?:unknown;longestActivity?:unknown}|undefined;
 holder[Symbol.for("semio.fleet.memory")]=(sample:{footprintMegabytes:number;heapMegabytes:number;residentMegabytes:number;budgetMegabytes:number}):void=>{view[3]=sample.footprintMegabytes;view[4]=sample.heapMegabytes;view[5]=sample.residentMegabytes;view[6]=sample.budgetMegabytes;};
 holder[Symbol.for("semio.fleet.turns")]=(turns:number):void=>{view[7]=turns;};
 holder[Symbol.for("semio.fleet.activity")]=(name:string):void=>{const index=activities.indexOf(name as never);if(index>=0)view[2]=index;};
 if(typeof earlier?.count==="number"&&typeof earlier.wallMs==="number"){const where=earlier.longestActivity??earlier.activity;holder[Symbol.for("semio.fleet.blockedRestart")]={count:earlier.count,lastMs:earlier.wallMs,...(earlier as {reason?:unknown}).reason==="stalled"?{stalled:true}:{},...typeof where==="string"&&/^[a-z]{1,12}$/u.test(where)?{activity:where}:{}};}
 const config:Watch={shared,beat:join(bootDirectory(root),"beat.json"),health:join(root,".cache","f","health.json"),parent:process.ppid,parentStart:readProcessStartV1(process.ppid),startedMs:Date.now(),base,source,blockMs:limits.blockMs,beatMs:limits.beatMs};
 try{const worker=new Worker(fileURLToPath(import.meta.url),{workerData:{semioBoot:config}});worker.unref();worker.on("error",()=>{});}catch{}
 let last=Date.now();
 setInterval(()=>{
  const now=Date.now(),late=now-last-250;
  last=now;view[0]=now;
  if(late>=limits.blockMs){const holder=globalThis as unknown as Record<symbol,{count:number;lastMs:number;maxMs:number}|undefined>,found=holder[record]??{count:0,lastMs:0,maxMs:0};holder[record]={count:found.count+1,lastMs:now,maxMs:Math.max(found.maxMs,late)};}
 },250).unref();
 return {phase:phase=>{phaseIndex(view,phase);}};
}

type Attempt=Readonly<{ran:true;code:number}>|Readonly<{ran:false;rejected:boolean;reason:string}>;

async function attempt(args:readonly string[],root:string,module:string,base:string,context:Context,options:Readonly<{worktree:boolean;force:boolean;phase?:(phase:"boot"|"open"|"run")=>void;watch?:string}>):Promise<Attempt>{
 const inside=relative(root,module);
 let run:Run;
 try{
  const directory=join(base,inside),load=async(...path:string[]):Promise<Record<string,unknown>>=>await import(pathToFileURL(join(directory,...path)).href) as Record<string,unknown>;
  run=(await load("🔁️replica","⌨️command","🟦️.ts")).runReplicaCommandV1 as Run;
  if(options.worktree){
   const report=await ((await load("🛡️resilience","🟦️.ts")).selfCheckV1 as Check)(directory,context.signal);
   if(!report.ok)throw Error(report.error??"self-check failed");
   if(args[0]!=="self-check"&&!options.force){
    const why=await ((await load("🛡️resilience","🟦️.ts")).startRejectionV1 as Reject)(root,await ((await load("🩺️attest","🟦️.ts")).codeDigestV1 as Digest)(directory));
    if(why!==null)return {ran:false,rejected:true,reason:`the code ${why}`};
   }
  }
 }catch(error){return {ran:false,rejected:false,reason:text(error)};}
 options.phase?.("open");
 const environment=options.watch===undefined?context.environment:{...context.environment,SEMIO_FLEET_CODE_WATCH:options.watch};
 try{return {ran:true,code:(await run(args,{...context,environment})).exitCode};}
 catch(error){context.notice(text(error));return {ran:true,code:1};}
}

async function inProcess(args:readonly string[],root:string,module:string,context:Context):Promise<number>{
 const strict=args[0]==="self-check";
 let first=true,lastResort:(()=>Promise<number>)|undefined;
 for(const snapshot of strict?[]:[undefined,...await snapshotsOf(root,context.signal)]){
  const base=snapshot===undefined?root:join(snapshot.directory,"files");
  claimSealed(root,base,process.pid);
  if(snapshot!==undefined&&await intact(snapshot.directory,context.signal)===undefined)continue;
  const result=await attempt(args,root,module,base,context,{worktree:snapshot===undefined,force:false,watch:snapshot===undefined?undefined:module});
  if(result.ran){if(snapshot!==undefined)context.notice(`Ran the sealed code ${base} until the worktree code starts again / Der versiegelte Code ${base} lief, bis der Code des Arbeitsverzeichnisses wieder startet`);return result.code;}
  if(result.rejected){lastResort=async()=>{const again=await attempt(args,root,module,root,context,{worktree:false,force:true});return again.ran?again.code:1;};}
  context.notice(`${first?"The code of the worktree":`The sealed code ${base}`} does not start (${result.reason}) / Der Code ${first?"des Arbeitsverzeichnisses":`des Snapshots ${base}`} startet nicht (${result.reason})`);
  first=false;
 }
 if(strict){
  const result=await attempt(args,root,module,root,context,{worktree:true,force:true});
  if(result.ran)return result.code;
  context.notice(result.reason);return 1;
 }
 if(lastResort!==undefined){context.notice("No sealed code starts either, running the worktree code after all / Auch kein versiegelter Code startet, der Code des Arbeitsverzeichnisses läuft trotzdem");return lastResort();}
 context.notice("No replica code starts: neither the worktree nor a sealed snapshot / Kein Replica-Code startet: weder das Arbeitsverzeichnis noch ein versiegelter Snapshot");
 return 1;
}

async function child(args:readonly string[],root:string,module:string,context:Context):Promise<number>{
 const {SEMIO_FLEET_BOOT_RELOAD_TOKEN:token,...environment}=context.environment;
 delete process.env.SEMIO_FLEET_BOOT_RELOAD_TOKEN;
 const limits=bootLimitsV1(environment),base=environment.SEMIO_FLEET_BOOT_BASE??root,source=environment.SEMIO_FLEET_BOOT_SOURCE??"worktree",worktree=resolve(base)===resolve(root);
 const dog=startWatchdog(root,base,source,limits);
 let ready=false,reload=false,progressExit:ReturnType<typeof setTimeout>|undefined;
 const owned=globalThis as unknown as Record<symbol,unknown>,progress=Symbol.for("semio.fleet.gitProgressRestart"),parent=process.ppid,parentStart=readProcessStartV1(parent);
 const armProgressExit=():boolean=>{
  if(!ready||context.signal.aborted||progressExit!==undefined||process.ppid!==parent||!parentLives(parent,parentStart))return false;
  progressExit=setTimeout(()=>process.exit(1),limits.graceMs);
  return true;
 };
 if(typeof token==="string"&&/^[a-f0-9]{32}$/u.test(token))owned[progress]=armProgressExit;
 const write:Sink=line=>{
  const started=line.startsWith("{\"version\":1,\"event\":\"started\""),waiting=!started&&line.startsWith("{\"version\":1,\"event\":\"blocked\"")&&line.includes("worktree-access-denied");
  if(started){ready=true;dog.phase("run");}
  if(line==='{"version":1,"event":"restarting"}')reload=true;
  if(started||waiting){try{writeAtomic(join(bootDirectory(root),"ready.json"),JSON.stringify({pid:process.pid,waiting}));}catch{}}
  context.write(line);
 };
 const fallback=worktree?undefined:JSON.stringify({guard:"code-fallback",source,reason:(environment.SEMIO_FLEET_BOOT_REASON??"").slice(0,512)});
 const result=await attempt(args,root,module,base,{...context,write,environment:fallback===undefined?environment:{...environment,SEMIO_FLEET_CODE_FALLBACK:fallback}},{worktree,force:environment.SEMIO_FLEET_BOOT_FORCE==="1",phase:dog.phase,watch:worktree?undefined:module}).finally(()=>{
  clearTimeout(progressExit);if(owned[progress]===armProgressExit)delete owned[progress];
 });
 if(result.ran){
  if(result.code===0&&ready&&reload&&!context.signal.aborted&&typeof token==="string"&&/^[a-f0-9]{32}$/u.test(token)){
   try{writeAtomic(join(bootDirectory(root),"ready.json"),JSON.stringify({pid:process.pid,waiting:false,reloadToken:token}));}
   catch{context.notice("The daemon could not record its graceful reload receipt / Der Daemon konnte sein geordnetes Neuladen nicht belegen");}
  }
  return result.code;
 }
 context.notice(`The code ${worktree?"of the worktree":`of ${base}`} does not start (${result.reason}) / Der Code ${worktree?"des Arbeitsverzeichnisses":`von ${base}`} startet nicht (${result.reason})`);
 try{writeAtomic(join(bootDirectory(root),"start-failure.json"),JSON.stringify({version:1,atMs:Date.now(),source,base,rejected:result.rejected,reason:result.reason.slice(0,2000)}));}catch{}
 return result.rejected?71:70;
}

/** 🩻️ What a blocked process of Linux or Windows says about itself where there is no `sample`: the thread table (`threadDumpV1`) and, on Linux, the memory and I/O the kernel counts for it (`/proc/<pid>/status`, `/proc/<pid>/io`) and the pressure of the machine (`/proc/pressure`), so the next record tells a loop that spins on the CPU from one that waits for a disk or for swap. Written to `file`; answers whether it wrote. Never throws.
 * @see https://docs.kernel.org/accounting/psi.html */
export async function blockedEvidenceV1(pid:number,file:string,milliseconds:number,platform:NodeJS.Platform=process.platform):Promise<boolean>{
 try{
  const read=(path:string):string=>{try{return readFileSync(path,"utf8").trim();}catch{return "unavailable";}};
  const parts=[`pid ${pid} platform ${platform} at ${new Date().toISOString()}`,await threadDumpV1(pid,milliseconds,platform)];
  if(platform==="linux")for(const path of [`/proc/${pid}/status`,`/proc/${pid}/io`,`/proc/${pid}/stat`,"/proc/pressure/cpu","/proc/pressure/memory","/proc/pressure/io","/proc/loadavg"])parts.push(`--- ${path}\n${read(path)}`);
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(file,parts.join("\n")+"\n");
  return true;
 }catch{return false;}
}

function sampled(pid:number,file:string,milliseconds:number):Promise<boolean>{
 return new Promise<boolean>(done=>{
  if(process.platform!=="darwin"){void blockedEvidenceV1(pid,file,milliseconds).then(done);return;}
  let finished=false,timer:ReturnType<typeof setTimeout>|undefined,proc:ReturnType<typeof spawn>;
  const finish=(ok:boolean):void=>{if(finished)return;finished=true;clearTimeout(timer);done(ok);};
  try{proc=spawn("sample",[String(pid),"3","-file",file],{stdio:"ignore",windowsHide:true});}catch{done(false);return;}
  timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(false);},milliseconds);
  proc.on("error",()=>{finish(false);});
  proc.on("close",code=>{finish(code===0&&existsSync(file));});
 });
}

/** 🐌️ Whether a daemon in the run phase made no progress: its completed-turn counter (`turns` of the beat) did not change for `stallMs`. A fresh beat proves nothing, only a completed turn does.
 * @see ../🧬️schema/🔣️.json `Stall` */
export function stallDueV1(phase:string|undefined,progressAtMs:number,nowMs:number,stallMs:number):boolean{return phase==="run"&&stallMs>0&&nowMs-progressAtMs>=stallMs;}

/** 🧮️ The constants of the escalating kill limit: how long a record of a blocked end counts as the streak of the next start, and how often the limit doubles at most.
 * @see ../🧬️schema/🔣️.json `Policy` */
export const BLOCK_KILL_POLICY_V1:Readonly<{streakWindowMs:number;maximumDoublings:number}>={streakWindowMs:3_600_000,maximumDoublings:6};

/** 🔁️ How many blocked ends in a row the record of the last one stands for: its `streak` while it is younger than the window, else 0 (a daemon that lived past the window, or a machine that rested, starts over with the plain limit). Pure; the Rust twin and the Python oracle play the same fixture.
 * @see ../🧪️tests/🧫️fixtures/🔣️.json `blockKill` */
export function blockedStreakV1(record:Readonly<{streak?:unknown;wallMs?:unknown}>|undefined,nowMs:number,windowMs:number=BLOCK_KILL_POLICY_V1.streakWindowMs):number{
 if(record===undefined||typeof record.wallMs!=="number"||!Number.isFinite(record.wallMs)||nowMs-record.wallMs>=windowMs||nowMs<record.wallMs)return 0;
 return typeof record.streak==="number"&&Number.isInteger(record.streak)&&record.streak>0?record.streak:1;
}

/** 📈️ The lag of the event loop at which the boot stage ends a running daemon: `killMs` doubled once per blocked end in a row (`streak`), at most `maximumDoublings` times and never above the ready limit `readyMs` (the bound of every other wait of the stage). A block that needs longer than `killMs` for work that is going on (a catch-up behind a slow disk or a swapping machine) was ended at the same point of the same work for ever, 629 times on a Linux worker, and never finished; with the doubling it finishes or, if it is a hang, is ended at the bound after a few rounds. Pure; the Rust twin and the Python oracle play the same fixture.
 * @see ../🧪️tests/🧫️fixtures/🔣️.json `blockKill` */
export function blockKillLimitV1(killMs:number,readyMs:number,streak:number,maximumDoublings:number=BLOCK_KILL_POLICY_V1.maximumDoublings):number{
 if(killMs<=0)return killMs;
 return Math.min(Math.max(killMs,readyMs),killMs*2**Math.min(Math.max(0,streak),maximumDoublings));
}

/** 🧵️ The threads of a process as text, per platform (`Stall.dumps` of the schema): macOS `sample`, Linux the task table of /proc, Windows the thread list of PowerShell; `unavailable: <why>` where the platform cannot say. Never throws. */
export async function threadDumpV1(pid:number,milliseconds:number,platform:NodeJS.Platform=process.platform):Promise<string>{
 const run=(command:string,args:readonly string[]):Promise<string>=>new Promise<string>(done=>{
  let out="",finished=false,proc:ReturnType<typeof spawn>;
  const finish=(text:string):void=>{if(finished)return;finished=true;clearTimeout(timer);done(text);};
  const timer=setTimeout(()=>{try{proc.kill("SIGKILL");}catch{}finish(`${out}\nunavailable: ${command} did not answer within ${milliseconds} ms`);},milliseconds);
  try{proc=spawn(command,[...args],{stdio:["ignore","pipe","pipe"],windowsHide:true});}catch(error){finish(`unavailable: ${String(error)}`);return;}
  proc.stdout?.on("data",(chunk:Buffer)=>{out+=chunk.toString("utf8");});
  proc.stderr?.on("data",(chunk:Buffer)=>{out+=chunk.toString("utf8");});
  proc.on("error",error=>{finish(`unavailable: ${error.message}`);});
  proc.on("close",()=>{finish(out);});
 });
 if(platform==="darwin")return run("sample",[String(pid),"3"]);
 if(platform==="win32")return run("powershell.exe",["-NoProfile","-NonInteractive","-Command",`Get-Process -Id ${pid} | Select-Object -ExpandProperty Threads | Format-Table Id,ThreadState,WaitReason,StartTime -AutoSize | Out-String -Width 200`]);
 try{
  const rows:string[]=[];
  for(const task of readdirSync(`/proc/${pid}/task`)){
   const read=(name:string):string=>{try{return readFileSync(`/proc/${pid}/task/${task}/${name}`,"utf8").trim();}catch{return "-";}};
   rows.push(`thread ${task} comm=${read("comm")} wchan=${read("wchan")} stat=${read("stat").split(" ").slice(2,3).join("")}\n${read("stack")}`);
  }
  return rows.join("\n");
 }catch(error){return `unavailable: ${String(error)}`;}
}

async function recordStall(root:string,pid:number,beat:Beat,stallMs:number,lines:readonly string[]):Promise<void>{
 const previous=readJson(restartFile(root)) as {count?:unknown}|undefined,count=(typeof previous?.count==="number"?previous.count:0)+1,stamp=new Date().toISOString().replace(/[:.]/gu,"-"),name=`stalled-${stamp}-${pid}`,directory=join(root,".cache","f","diagnostics",name);
 const write=(sample:string|null):void=>{try{writeAtomic(restartFile(root),JSON.stringify({version:1,count,pid,wallMs:Date.now(),lagMs:beat.lagMs??0,phase:beat.phase??"run",reason:"stalled",judge:judgeV1(),activity:beat.activity??null,sample,diagnostics:name,...beat.longestMs===undefined?{}:{longestMs:beat.longestMs,longestActivity:beat.longestActivity??null}}));}catch{}};
 write(null);
 try{
  mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"activity.json"),JSON.stringify({version:1,pid,wallMs:Date.now(),activity:beat.activity??null,turns:beat.turns??0,stallMs,beat}));
  writeFileSync(join(directory,"log-tail.txt"),lines.slice(-200).join("\n")+"\n");
  writeFileSync(join(directory,"threads.txt"),await threadDumpV1(pid,10_000));
  write(null);
 }catch{}
 try{for(const stale of readdirSync(join(root,".cache","f","diagnostics")).filter(item=>/^stalled-/u.test(item)&&item!==name).sort().slice(0,-5))rmSync(join(root,".cache","f","diagnostics",stale),{recursive:true,force:true});}catch{}
}

/** 🧑‍⚖️ The digest of this supervisor file: a record that carries it says which judge ended the daemon, so a code is blamed only by its own supervisor and never by the older one that runs its cold start. */
function judgeV1():string{try{return createHash("sha256").update(readFileSync(fileURLToPath(import.meta.url))).digest("hex");}catch{return "";}}

async function recordBlock(root:string,pid:number,beat:Beat,reason:"blocked"|"silent"):Promise<void>{
 const previous=readJson(restartFile(root)) as {count?:unknown;streak?:unknown;wallMs?:unknown}|undefined,count=(typeof previous?.count==="number"?previous.count:0)+1,streak=blockedStreakV1(previous,Date.now())+1,name=`loop-blocked-${pid}.sample.txt`;
 const write=(sample:string|null):void=>{try{writeAtomic(restartFile(root),JSON.stringify({version:1,count,streak,pid,wallMs:Date.now(),lagMs:beat.lagMs??0,phase:beat.phase??"run",reason,judge:judgeV1(),activity:beat.activity??null,sample,...beat.longestMs===undefined?{}:{longestMs:beat.longestMs,longestActivity:beat.longestActivity??null}}));}catch{}};
 write(null);
 if(await sampled(pid,join(bootDirectory(root),name),10_000)){write(name);try{copyFileSync(join(bootDirectory(root),name),join(bootDirectory(root),"loop-blocked-sample.txt"));}catch{}}
 try{for(const stale of readdirSync(bootDirectory(root)).filter(item=>/^loop-blocked-\d+\.sample\.txt$/u.test(item)&&item!==name).sort().slice(0,-2))rmSync(join(bootDirectory(root),stale),{force:true});}catch{}
}

const priorityModuleRelativeV1=["🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🌐️remote-execution","🛰️sidecar","🪜️priority","🟦️.ts"];

/** 🏎️ Puts this process (the boot stage or the daemon child, whose watchdog thread shares its priority) into the declared class of the `replica` service before it runs, so a service manager that starts it lower (a Windows task without `<Priority>` runs below normal) cannot starve its event loop and its beat behind other work on a saturated machine; reports the outcome on `notice` and never throws. See `../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🟦️.ts`. */
async function applyReplicaPriorityV1(root:string,notice:Sink):Promise<void>{
 try{
  const module=await import(pathToFileURL(join(root,...priorityModuleRelativeV1)).href) as {applyServiceUnitPriorityV1(service:string):unknown;servicePriorityTextV1(result:unknown):string};
  notice(module.servicePriorityTextV1(module.applyServiceUnitPriorityV1("replica")));
 }catch(error){notice(`replica scheduling: not applied (${text(error)}) / replica Scheduling: nicht angewendet (${text(error)})`);}
}


/** 🔁️ Runs one candidate daemon and starts the same candidate again as long as the stall watchdog restarted it: the stage process itself stays, only its child is replaced.
 * @see ./🐕️activity-watchdog/🟦️.ts */
async function candidate(args:readonly string[],root:string,environment:Readonly<Record<string,string|undefined>>,limits:BootLimitsV1,signal:AbortSignal,notice:Sink,base:string,source:"worktree"|"snapshot"|"store",reason:string,force:boolean):Promise<Outcome>{
 for(;;){
  const outcome=await candidateOnce(args,root,environment,limits,signal,notice,base,source,reason,force);
  if(outcome.kind!=="respawn"||signal.aborted)return outcome.kind==="respawn"?{kind:"exit",code:143}:outcome;
 }
}

function candidateOnce(args:readonly string[],root:string,environment:Readonly<Record<string,string|undefined>>,limits:BootLimitsV1,signal:AbortSignal,notice:Sink,base:string,source:"worktree"|"snapshot"|"store",reason:string,force:boolean):Promise<Attempt1>{
 return new Promise<Attempt1>(done=>{
  const startedAt=Date.now(),beatFile=join(bootDirectory(root),"beat.json"),readyFile=join(bootDirectory(root),"ready.json");
  let ready=false,waiting=false,stopping=false,finished=false,killed="",termTimer:ReturnType<typeof setTimeout>|undefined;
  let directed:DirectiveV1|undefined,directing=false,directedAt=0,chain:Promise<void>=Promise.resolve();const refusedSeen=new Set<string>();
  let respawn=false,watchdog:(()=>Promise<unknown>)|undefined,staleReport:(()=>void)|undefined,unpublishedReport:(()=>void)|undefined,divergenceReport:(()=>Promise<void>)|undefined,watchPollMs=30_000,watchedAt=startedAt,watching=false;
  const restartStalled=(why:string):void=>{if(stopping||finished)return;respawn=true;killed=killed||`activity-stall-restart: ${why}`;halt(limits.graceMs);};
  const where=originOf(root);
  if(where!==undefined)void import(pathToFileURL(join(root,...bootModuleRelativeV1.split("/"),"🔁️replica","🛟️supervisor","🐕️activity-watchdog","🟦️.ts")).href).then((loaded:{createRealActivityWatchdogV1:(input:unknown)=>()=>Promise<unknown>;ACTIVITY_WATCHDOG_POLICY_V1:{pollMs:number}})=>{watchPollMs=loaded.ACTIVITY_WATCHDOG_POLICY_V1.pollMs;watchdog=loaded.createRealActivityWatchdogV1({root,origin:where.originId,store:where.store,storeMs:limits.storeMs,environment,spawnMs:startedAt,say:notice,restart:restartStalled});}).catch(()=>{});
  if(where!==undefined)void import(pathToFileURL(join(root,...bootModuleRelativeV1.split("/"),"🔁️replica","📣️stale-report","🟦️.ts")).href).then((loaded:{createRealStaleWriteReporterV1:(input:unknown)=>()=>void})=>{staleReport=loaded.createRealStaleWriteReporterV1({root,origin:where.originId,say:notice});}).catch(()=>{});
  if(where!==undefined)void import(pathToFileURL(join(root,...bootModuleRelativeV1.split("/"),"🔁️replica","📣️unpublished-report","🟦️.ts")).href).then((loaded:{createRealUnpublishedEditReporterV1:(input:unknown)=>()=>void})=>{unpublishedReport=loaded.createRealUnpublishedEditReporterV1({root,origin:where.originId,say:notice});}).catch(()=>{});
  if(where!==undefined)void import(pathToFileURL(join(root,...bootModuleRelativeV1.split("/"),"🔁️replica","📣️divergence-report","🟦️.ts")).href).then((loaded:{createRealDivergenceReporterV1:(input:unknown)=>()=>Promise<void>})=>{divergenceReport=loaded.createRealDivergenceReporterV1({root,origin:where.originId,store:where.store,say:notice});}).catch(()=>{});
  const proc=spawn(process.execPath,[fileURLToPath(import.meta.url),"--boot-child",...args],{env:{...environment,SEMIO_FLEET_BOOT_BASE:base,SEMIO_FLEET_BOOT_SOURCE:source,SEMIO_FLEET_BOOT_REASON:reason,SEMIO_FLEET_BOOT_FORCE:force?"1":""} as NodeJS.ProcessEnv,stdio:["inherit","pipe","pipe"],windowsHide:true});
  claimSealed(root,base,proc.pid);
  let errorTail="";
  const stampedOut=stampingV1(text=>{remember(text);try{process.stdout.write(text);}catch{}}),stampedErr=stampingV1(text=>{remember(text);try{process.stderr.write(text);}catch{}});
  proc.stdout?.on("data",(chunk:Buffer)=>{stampedOut.write(chunk.toString("utf8"));});
  proc.stderr?.on("data",(chunk:Buffer)=>{stampedErr.write(chunk.toString("utf8"));errorTail=(errorTail+chunk.toString("utf8")).slice(-4000);});
  proc.once("close",()=>{stampedOut.end();stampedErr.end();});
  let recording=false,ownedBeat:Beat|undefined,ownedBeatAt=startedAt;
  const pid=proc.pid??0,ring:string[]=[],remember=(text:string):void=>{for(const line of text.split("\n"))if(line!==""){ring.push(line);if(ring.length>400)ring.splice(0,ring.length-200);}};
  let progressAt=startedAt,turnsSeen=-1;
  const killLimitMs=blockKillLimitV1(limits.killMs,limits.readyMs,blockedStreakV1(readJson(restartFile(root)) as {streak?:unknown;wallMs?:unknown}|undefined,startedAt));
  const kill=(why:string,beat?:Beat,reason?:"blocked"|"silent"|"stalled"):void=>{
   killed=killed||why;
   if(beat!==undefined&&reason==="stalled"&&beat.phase==="run"){
    if(recording)return;
    recording=true;
    void recordStall(root,pid,beat,limits.stallMs,ring).catch(()=>{}).finally(()=>{if(!finished&&!stopping)try{proc.kill("SIGKILL");}catch{}});
    return;
   }
   if(beat!==undefined&&reason!==undefined&&reason!=="stalled"&&beat.phase==="run"){
    if(recording)return;
    recording=true;
    void recordBlock(root,pid,beat,reason).catch(()=>{}).finally(()=>{if(!finished&&!stopping)try{proc.kill("SIGKILL");}catch{}});
    return;
   }
   try{proc.kill("SIGKILL");}catch{}
  };
  const watch=setInterval(()=>{
   const seen=readJson(beatFile) as Beat|undefined,now=Date.now();
   const marker=readJson(readyFile) as {pid?:number;waiting?:boolean}|undefined;
   if(marker?.pid===pid){ready=marker.waiting!==true;waiting=marker.waiting===true;}
   if(seen?.pid===pid&&typeof seen.wallMs==="number"&&Number.isFinite(seen.wallMs)&&seen.wallMs>=ownedBeatAt&&seen.wallMs<=now){ownedBeat=seen;ownedBeatAt=seen.wallMs;}
   const beat=ownedBeat;
   if(beat!==undefined){
    if(beat.phase==="run")ready=true;
    if(!stopping&&now-ownedBeatAt>30_000)kill("the watchdog of the daemon fell silent",beat,"silent");
    if(beat.phase==="run"&&(beat.turns??0)!==turnsSeen){turnsSeen=beat.turns??0;progressAt=now;}
    if(!stopping&&!recording&&stallDueV1(beat.phase,progressAt,now,limits.stallMs)){const seconds=Math.round((now-progressAt)/1000),where=beat.activity===undefined||beat.activity==="idle"?"":beat.activity;kill(`stalled-restart: no turn completed for ${seconds} s${where===""?"":` in ${where}`}, evidence in .cache/f/diagnostics / stalled-restart: seit ${seconds} s keine Runde abgeschlossen${where===""?"":` in ${where}`}, Beweise in .cache/f/diagnostics`,beat,"stalled");}
    else if(!stopping&&beat.phase==="run"&&(beat.lagMs??0)>=killLimitMs)kill(`the event loop was blocked for ${Math.round((beat.lagMs??0)/1000)} s${beat.activity===undefined||beat.activity==="idle"?"":` in ${beat.activity}`}`,beat,"blocked");
   }
   if(!stopping&&!directing&&now-directedAt>=directivePollMs(environment)){
    directedAt=now;directing=true;
    void readDirective(root,limits.storeMs).then(found=>{
     if(found===undefined||stopping)return;
     if(found.verdict.kind==="due")begin(found.verdict.directive);
     else if(found.verdict.kind==="refused"&&!refusedSeen.has(found.digest)){refusedSeen.add(found.digest);void publish({version:1,originId:originOf(root)?.originId??"unknown",sequence:found.sequence,by:found.by,state:"refused",classification:"refused-directive",pid:process.pid,atMs:Date.now(),exitCode:null,forced:false,reason:found.verdict.why,message:directedMessageV1("refused",found.sequence,found.by,found.verdict.why)});}
    }).catch(()=>{}).finally(()=>{directing=false;});
   }
   if(ready&&!stopping&&!watching&&now-watchedAt>=watchPollMs&&(watchdog!==undefined||staleReport!==undefined||unpublishedReport!==undefined||divergenceReport!==undefined)){watchedAt=now;watching=true;try{staleReport?.();}catch{}try{unpublishedReport?.();}catch{}try{void divergenceReport?.().catch(()=>{});}catch{}void(watchdog===undefined?Promise.resolve():watchdog()).catch(()=>{}).finally(()=>{watching=false;});}
   if(!ready&&!waiting&&now-startedAt>limits.readyMs&&!stopping)kill(`the daemon was not ready after ${Math.round(limits.readyMs/1000)} s`);
  },Math.max(20,Math.min(1000,limits.beatMs)));
  const halt=(graceMs:number):void=>{
   if(stopping||finished)return;
   stopping=true;
   try{proc.kill("SIGTERM");}catch{}
   termTimer=setTimeout(()=>{kill("did not stop within the grace period");},graceMs);
  };
  const stop=():void=>{halt(limits.graceMs);};
  const publish=(outcome:DirectedOutcomeV1):Promise<void>=>chain=chain.then(()=>publishDirected(root,outcome,limits.storeMs));
  const outcomeOf=(directive:DirectiveV1,state:"stopping"|"refused",exitCode:number|null,forced:boolean):DirectedOutcomeV1=>({version:1,originId:directive.originId,sequence:directive.sequence,by:directive.by,state,classification:"directed-restart",pid:process.pid,atMs:Date.now(),exitCode,forced,reason:directive.reason,message:directedMessageV1(state,directive.sequence,directive.by)});
  const begin=(directive:DirectiveV1):void=>{
   if(stopping||finished)return;
   try{if(directive.mode==="adopt-store")writeAtomic(adoptStoreFile(root),JSON.stringify({version:1,sequence:directive.sequence,by:directive.by,atMs:Date.now()}));if(directive.mode==="rebaseline"||directive.mode==="adopt-store")writeAtomic(rebaselineFile(root),JSON.stringify({version:1,sequence:directive.sequence,by:directive.by,atMs:Date.now()}));writeAtomic(handledFile(root),JSON.stringify({version:1,sequence:directive.sequence}));}catch{return;}
   directed=directive;
   void publish(outcomeOf(directive,"stopping",null,false));
   notice(`Directed restart ${directive.sequence} of ${directive.by}: stopping the daemon, it is respawned (not a watchdog kill) / Angewiesener Neustart ${directive.sequence} von ${directive.by}: der Daemon wird beendet und neu gestartet (kein Wächter-Abschuss)`);
   halt(directive.drainMs??limits.graceMs);
  };
  if(signal.aborted)stop();else signal.addEventListener("abort",stop,{once:true});
  const end=(outcome:Attempt1):void=>{if(finished)return;finished=true;clearInterval(watch);clearTimeout(termTimer);signal.removeEventListener("abort",stop);rmSync(beatFile,{force:true});rmSync(readyFile,{force:true});done(outcome);};
  proc.on("error",error=>{end({kind:"early",code:1,reason:`could not start: ${error.message}`});});
  proc.on("exit",(code,name)=>{
   const status=code??(name===null?1:128+({SIGTERM:15,SIGINT:2,SIGKILL:9,SIGHUP:1} as Record<string,number>)[name]!||1),uptime=Date.now()-startedAt;
   if(stopping&&respawn&&directed===undefined){notice(`The stage restarts the daemon (${killed}) and stays itself / Die Stufe startet den Daemon neu (${killed}) und bleibt selbst bestehen`);end({kind:"respawn"});return;}
   if(stopping&&directed!==undefined){void publish(outcomeOf(directed,"stopping",code,killed!=="")).finally(()=>{end({kind:"exit",code:75});});return;}
   if(stopping)return end({kind:"exit",code:killed===""?code??0:status});
   if(code===0||code===74||code===75)return end({kind:"exit",code:code});
   if(!ready||uptime<limits.earlyMs){notice(`The daemon of ${source==="worktree"?"the worktree":base} ended after ${Math.round(uptime/1000)} s with ${name??`exit code ${code}`}${killed===""?"":` (${killed})`} / Der Daemon von ${source==="worktree"?"dem Arbeitsverzeichnis":base} endete nach ${Math.round(uptime/1000)} s mit ${name??`Exit-Code ${code}`}`);const detail=errorTail.split(/\r?\n/u).map(line=>line.trim()).filter(line=>line!==""&&!line.includes("scheduling:")).slice(-2).join(" | ").slice(-300);return end({kind:"early",code:status,reason:killed===""?`exit ${status}${detail===""?"":`: ${detail}`}`:killed});}
   notice(`The daemon ended with ${name??`exit code ${code}`}${killed===""?"":` (${killed})`} / Der Daemon endete mit ${name??`Exit-Code ${code}`}`);
   return end({kind:"exit",code:status});
  });
 });
}

/** 🪧️ Notes that `pid` runs from the sealed snapshot that holds `base` (its `files` folder), so that no prune takes its code away; `base` of the worktree is noted nowhere. Written with built-ins only, in the form of `claimCodeSnapshotV1` of the resilience module, which this file must not need in order to start a fallback.
 * @see ../../🛡️resilience/🧬️schema/🔣️.json `CodeUse` */
export function claimSealed(root:string,base:string,pid:number|undefined):void{
 const parts=relative(join(root,".cache","f","k"),base).split(sep);
 if(pid===undefined||parts.length!==2||parts[1]!=="files"||!/^[0-9a-f]{12}$/u.test(parts[0]!))return;
 try{const directory=join(root,".cache","f","k","use");mkdirSync(directory,{recursive:true});writeFileSync(join(directory,`${parts[0]}-${pid}.json`),JSON.stringify({version:1,pid,markedMs:Date.now()}));}catch{}
}

/** 🔓️ Starts the reclaimer of a stale `.git/index.lock` from the module of the worktree (a dynamic import, so a missing or broken module only means no reclaiming); it runs as long as `signal` is not aborted, whatever the daemon does.
 * @see ../🔓️index-lock/🟦️.ts */
async function reclaimIndexLock(root:string,module:string,signal:AbortSignal,notice:Sink):Promise<void>{
 try{
  const loaded=await import(pathToFileURL(join(module,"🔁️replica","🔓️index-lock","🟦️.ts")).href) as {startIndexLockReclaimerV1?:(options:{root:string;notice:Sink},signal:AbortSignal)=>void};
  loaded.startIndexLockReclaimerV1?.({root,notice},signal);
 }catch{}
}

async function supervise(args:readonly string[],root:string,module:string,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal,notice:Sink):Promise<number>{
 const limits=bootLimitsV1(environment);
 void reclaimIndexLock(root,module,signal,notice);
 void confirmDirected(root,limits.storeMs);
 const sealedFile=join(bootDirectory(root),"sealed-run.json"),requested=readJson(sealedFile) as {digest?:unknown}|undefined;
 if(requested!==undefined){
  rmSync(sealedFile,{force:true});
  const wanted=typeof requested.digest==="string"&&/^[0-9a-f]{64}$/u.test(requested.digest)?requested.digest:undefined,directory=wanted===undefined?undefined:snapshotDirectory(root,wanted);
  if(wanted!==undefined&&directory!==undefined&&await intact(directory,signal)!==undefined){
   notice(`Running the sealed code ${wanted.slice(0,12)} that an upgrade installed and checked / Der versiegelte Code ${wanted.slice(0,12)} läuft, den ein Upgrade installiert und geprüft hat`);
   const sealed=await candidate(args,root,{...environment,SEMIO_FLEET_CODE_WATCH:module},limits,signal,notice,join(directory,"files"),"snapshot","a sealed upgrade was requested / ein versiegeltes Upgrade wurde angefordert",false);
   if(sealed.kind==="exit")return sealed.code;
   refuse(root,wanted);
  }
 }
 let rejected=false,reason="";
 const first=await candidate(args,root,environment,limits,signal,notice,root,"worktree","",false);
 if(first.kind==="exit")return first.code;
 rejected=first.code===71;reason=first.reason;
 const why=rejected?"the code on disk ran before and was superseded":`the worktree code does not start: ${reason}`;
 const tried=new Set<string>();
 const run=async(directory:string,digest:string,source:"snapshot"|"store"):Promise<number|undefined>=>{
  tried.add(digest);
  notice(`Running the sealed code ${directory} until the worktree code starts again / Der versiegelte Code ${directory} läuft, bis der Code des Arbeitsverzeichnisses wieder startet`);
  const outcome=await candidate(args,root,{...environment,SEMIO_FLEET_CODE_WATCH:module},limits,signal,notice,join(directory,"files"),source,why,false);
  if(outcome.kind==="exit")return outcome.code;
  refuse(root,digest);
  return undefined;
 };
 const offered=await storeOffers(root,limits,Date.now());
 const fetchOffer=async(offer:Offer):Promise<number|undefined>=>{
  if(signal.aborted)return 143;
  if(tried.has(offer.digest))return undefined;
  const directory=await install(root,offer,limits,signal);
  if(directory===undefined){notice(`The code ${offer.digest.slice(0,12)} of the store could not be fetched / Der Code ${offer.digest.slice(0,12)} des Stores konnte nicht geholt werden`);return undefined;}
  return run(directory,offer.digest,"store");
 };
 const locals=await snapshotsOf(root,signal),plan=codeSourcePlanV1(locals,offered?.offers??[]);
 for(const step of plan){
  if(signal.aborted)return 143;
  if(tried.has(step.digest))continue;
  if(step.source==="store"){
   const offer=offered?.offers.find(item=>item.digest===step.digest);
   const code=offer===undefined?undefined:await fetchOffer(offer);
   if(code!==undefined)return code;
   continue;
  }
  const snapshot=locals.find(item=>item.digest===step.digest);
  if(snapshot===undefined)continue;
  if(await intact(snapshot.directory,signal)===undefined){notice(`The sealed code ${snapshot.directory} is damaged and skipped / Der versiegelte Code ${snapshot.directory} ist beschädigt und wird übersprungen`);continue;}
  const code=await run(snapshot.directory,snapshot.digest,"snapshot");
  if(code!==undefined)return code;
 }
 if(rejected){
  notice("No sealed code starts either, running the worktree code after all / Auch kein versiegelter Code startet, der Code des Arbeitsverzeichnisses läuft trotzdem");
  const last=await candidate(args,root,environment,limits,signal,notice,root,"worktree","",true);
  return last.code;
 }
 notice("No replica code starts: neither the worktree, a sealed snapshot nor a snapshot of the store / Kein Replica-Code startet: weder das Arbeitsverzeichnis, ein versiegelter Snapshot noch ein Snapshot des Stores");
 await bootSleepV1(Math.min(5_000,limits.earlyMs),signal);
 return 1;
}

const stageSignature=(root:string):string=>join(bootDirectory(root),"stage.json");

/** 🛟️ Runs one replica command against a repository root with explicit sinks: stdout lines and stderr lines; returns the process exit code. This file is the stable entry the service managers run, so it imports nothing but Node built-ins and keeps every other module behind a dynamic import. `run` is supervised: the daemon runs in a child process of the code of the worktree, and when that child ends within `earlyMs` (60 s) of its start or before it was ready (any import, self-check or state-open failure, a crash, a hang) the next code is tried: the newest sealed snapshot below `.cache/f/k/` that is intact and not refused, then a snapshot a healthy daemon published to `<store>/v1/bootstrap/code/` (fetched, hash-verified and sealed locally), and only as a last resort the worktree code that was refused as a revert. A machine on such a fallback code keeps replicating, reports the guard `code-fallback` and switches to the worktree code as soon as that passes the self-check. A watchdog thread in the child writes `.cache/f/boot/beat.json` and records an event loop blocked for `blockMs` as a failure; the supervisor ends a child blocked for `killMs`, forwards `SIGTERM` and kills a child that does not stop within `graceMs`. Every other command runs in this process, from the worktree code or the newest intact sealed snapshot that starts; `self-check` never falls back. */
export async function runReplicaScriptV1(args:readonly string[],root:string,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal,write:Sink,notice:Sink,readStdin?:()=>Promise<string>,moduleRoot?:string):Promise<number>{
 claimSealed(root,resolve(import.meta.dirname,"..","..","..","..","..","..",".."),process.pid);
 const module=moduleRoot??(dirname(import.meta.dirname)===bootDirectory(root)||import.meta.dirname===bootDirectory(root)?join(root,...bootModuleRelativeV1.split("/")):resolve(import.meta.dirname,"..",".."));
 if(args[0]==="run")return supervise(args,root,module,environment,signal,notice);
 return inProcess(args,root,module,{root,environment,signal,write,notice,...readStdin===undefined?{}:{readStdin}});
}

/** 🪞️ The location of the verified copy of this file outside the module, which a healthy daemon refreshes (`.cache/f/boot/stage.ts`) and which the worktree file prefers: the copy ran on this machine before, the worktree file may have arrived a second ago as part of a mixed change set. */
export function bootCopyV1(root:string):Readonly<{script:string;signature:string}>{return {script:join(bootDirectory(root),"stage.ts"),signature:stageSignature(root)};}

async function delegate(root:string):Promise<((...parameters:Parameters<typeof runReplicaScriptV1>)=>Promise<number>)|undefined>{
 const {script,signature}=bootCopyV1(root);
 try{
  if(!existsSync(script)||import.meta.dirname===bootDirectory(root))return undefined;
  const expected=(readJson(signature) as {sha256?:unknown}|undefined)?.sha256;
  if(typeof expected!=="string"||sha(readFileSync(script))!==expected)return undefined;
  const loaded=await import(pathToFileURL(script).href) as {runReplicaScriptV1?:unknown};
  return typeof loaded.runReplicaScriptV1==="function"?loaded.runReplicaScriptV1 as never:undefined;
 }catch{return undefined;}
}

async function readStandardInput():Promise<string>{
 if(process.stdin.isTTY)return "";
 const chunks:Buffer[]=[];
 for await(const chunk of process.stdin)chunks.push(Buffer.from(chunk as Uint8Array));
 return Buffer.concat(chunks).toString("utf8");
}

const entry=process.argv[1],canonical=(path:string):string=>{const real=realpathSync(path);return process.platform==="win32"?real.toLowerCase():real;};

/** 🕰️ One log line with its wall time (`LogStamp` of the schema): a JSON event line gets `"at":"<ISO 8601 UTC>"` right after the opening brace, any other line gets the time and a space in front; an empty line stays empty.
 * @see ../🧬️schema/🔣️.json */
export function stampLogLineV1(line:string,atMs:number):string{
 if(line==="")return line;
 const at=new Date(atMs).toISOString();
 return line.startsWith("{")&&line.endsWith("}")?`{"at":"${at}",${line.slice(1)}`:`${at} ${line}`;
}

/** 🧵️ A sink that stamps every complete line of a text stream: `write` takes chunks of any size, `end` stamps the unfinished last line. */
export function stampingV1(sink:(text:string)=>void,now:()=>number=Date.now):Readonly<{write(chunk:string):void;end():void}>{
 let rest="";
 return {
  write(chunk){const parts=(rest+chunk).split("\n");rest=parts.pop()??"";if(parts.length>0)sink(parts.map(line=>stampLogLineV1(line,now())).join("\n")+"\n");},
  end(){if(rest!==""){sink(stampLogLineV1(rest,now())+"\n");rest="";}},
 };
}

/** 🚪️ Runs the script `argv` (the arguments after the script name) with the process signals wired to an abort and the process streams as sinks, and returns the exit code. A stop signal always ends the process: when the run has not returned `graceMs` minus five seconds after the abort (a read stuck in the kernel on a blocked folder or a hard network mount cannot be cancelled), the process exits with 143 on its own. `📜️script.ts` (the trampoline the service managers run) calls it when no installed boot program takes over; the daemon child (`--boot-child`) and the copy in `.cache/f/boot/stage.ts` reach it through the same path. */
export async function scriptMainV1(argv:readonly string[]):Promise<number>{
 const controller=new AbortController(),stop=():void=>{controller.abort();setTimeout(()=>{process.exit(143);},Math.max(1000,bootLimitsV1(process.env).graceMs-5000)).unref?.();},signals:NodeJS.Signals[]=process.platform==="win32"?["SIGINT","SIGTERM","SIGBREAK","SIGHUP"]:["SIGINT","SIGTERM"];
 for(const name of signals)process.once(name,stop);
 const staged=import.meta.dirname.endsWith(join(".cache","f","boot")),worktreeRoot=process.env.SEMIO_FLEET_BOOT_ROOT??(staged?resolve(import.meta.dirname,"../../.."):resolve(import.meta.dirname,"../../../../../../..")),out:Sink=line=>{process.stdout.write(`${line}\n`);},err:Sink=line=>{process.stderr.write(`${line}\n`);};
 const childMode=argv[0]==="--boot-child",args=argv.slice(childMode?1:0);
 if(args[0]==="run")await applyReplicaPriorityV1(worktreeRoot,err);
 const base=process.env.SEMIO_FLEET_BOOT_BASE,module=staged||(base!==undefined&&base!==""&&resolve(base)!==resolve(worktreeRoot))?join(worktreeRoot,...bootModuleRelativeV1.split("/")):resolve(import.meta.dirname,"..","..");
 let code:number;
 if(childMode){
  code=await child(args,worktreeRoot,module,{root:worktreeRoot,environment:process.env,signal:controller.signal,write:out,notice:err,readStdin:readStandardInput});
  setTimeout(()=>{process.exit(code);},3000).unref();
 }else{
  const run=args[0]==="run"?await delegate(worktreeRoot):undefined;
  code=await (run??runReplicaScriptV1)(args,worktreeRoot,process.env,controller.signal,out,err,readStandardInput,run===undefined?module:undefined);
 }
 for(const name of signals)process.removeListener(name,stop);
 return code;
}

if(isMainThread&&entry!==undefined&&entry!==""&&(()=>{try{return canonical(entry)===canonical(fileURLToPath(import.meta.url));}catch{return false;}})())process.exitCode=await scriptMainV1(process.argv.slice(2));
