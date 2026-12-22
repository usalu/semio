/** 🧹️ The coordinator side sweep of the disk content of the workers: every round reads a rolling window of the manifests (`Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json`) of every live worker through the read-only gate verb `read` and answers a file that holds other bytes than the coordinator's with the existing authority republish (`reassert-authority`), only while the coordinator's file is the content of the newest journal event of the path, the worker's bytes are the content of an earlier put of the path (an edit the fleet never held is not published yet and is left alone: 2026-12-22, three republishes over an unpublished manifest edit) and the worker did not touch its file for `quietMilliseconds`. The journal and the attestation vouch for heads, never for the bytes on a worker's disk (g1-m11, g1-m13, g1-m20 and five more held the 3025 bytes of an older `gateway-tools/Cargo.toml` for two days, `sync` true, every digest equal). Plain `.mjs` so the healer sidecar runs it without a type step. Oracle: `./🧪️tests/🐍️oracle/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 * @see ../🩹️held-release/↩️restore/🟨️.mjs
 * @see ../../../🏛️authority/🟨️.mjs
 */
import {randomBytes} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {pendingAuthorityRequestsV1,writeAuthorityBatchV1} from "../../../🏛️authority/🟨️.mjs";
import {heldReleaseCurrentV1,heldReleaseHlcCompareV1,heldReleaseIgnoredV1} from "../🩹️held-release/🟨️.mjs";
import {heldRestoreHistoryV1} from "../🩹️held-release/↩️restore/🟨️.mjs";
import schemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ The disk sweep schema. */
export const diskSweepSchemaV1=schemaDocument;

/** 📐️ The disk sweep policy (`Policy` of the schema). */
export const diskSweepPolicyV1=Object.freeze(diskSweepSchemaV1.definitions.Policy.const);

const isSha=value=>typeof value==="string"&&/^[0-9a-f]{64}$/u.test(value);
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};

/** 🗣️ A typed notice of the heal audit, both languages filled in. */
export function diskSweepNoticeV1(key,params={}){
 const row=diskSweepSchemaV1.definitions.Messages.const[key],strings=Object.fromEntries(Object.entries(params).map(([name,value])=>[name,String(value)]));
 const fill=text=>text.replace(/\{([a-z]+)\}/gu,(whole,name)=>strings[name]??whole);
 return {key,params:strings,en:fill(row.en),de:fill(row.de)};
}

/** ↕️ The order of two paths: by the bytes of their UTF-8 form (never by UTF-16 units, so every language sorts alike). */
export const diskSweepCompareV1=(left,right)=>Buffer.compare(Buffer.from(left,"utf8"),Buffer.from(right,"utf8"));

/** 🚫️ Whether a path is never swept: no plain relative path, below a closed prefix, with a closed part or not one of the named files. */
export function diskSweepExcludedV1(path,policy=diskSweepPolicyV1){
 if(typeof path!=="string"||path===""||path.startsWith("/")||path.includes("\0")||path.includes("\\"))return true;
 const parts=path.split("/");
 if(parts.some(part=>part===""||part==="."||part===".."||policy.excludedParts.includes(part)))return true;
 return policy.excludedPrefixes.some(prefix=>path.startsWith(prefix))||!policy.names.includes(parts[parts.length-1]);
}

/** 🎯️ The paths to sweep out of a list of repository paths: order kept, duplicates and excluded paths dropped.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `selectCases` */
export function diskSweepSelectV1(listed,policy=diskSweepPolicyV1){
 const seen=new Set(),out=[];
 for(const path of listed){if(seen.has(path)||diskSweepExcludedV1(path,policy))continue;seen.add(path);out.push(path);}
 return out;
}

/** 🪟️ The rolling window of a round: the paths strictly after the cursor (by `diskSweepCompareV1`, the cursor need not be in the list), at most `count`; `next` is the last path of the window while more follow, `null` at the end, so the next round starts again at the beginning.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `windowCases` */
export function diskSweepWindowV1(paths,cursor,count){
 const rest=cursor===null||cursor===undefined?paths:paths.filter(path=>diskSweepCompareV1(path,cursor)>0),window=rest.slice(0,count);
 return {window,next:rest.length>count?window[window.length-1]:null};
}

/** ⚖️ The verdict on one file of one worker, a pure function shared with the Python oracle through the fixture (see `Case` of the schema).
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `cases` */
export function diskSweepVerdictV1(input,policy=diskSweepPolicyV1){
 if(diskSweepExcludedV1(input.path,policy))return "excluded";
 if(input.ignored)return "ignored";
 if(!isSha(input.coordinator))return "no-coordinator";
 if(input.worker===null)return "absent";
 if(input.worker===input.coordinator)return "equal";
 if(input.head!==input.coordinator)return "unregistered";
 if(input.older!==true)return "unproven";
 if(input.ageMilliseconds===null||input.ageMilliseconds<policy.quietMilliseconds)return "recent";
 if(input.attempts>=policy.maximumAttempts)return "exhausted";
 if(input.sinceMilliseconds!==null&&input.sinceMilliseconds<policy.cooldownMilliseconds)return "cooling";
 return "republish";
}

/** 📋️ The manifests of the worktree: the tracked files and the untracked ones git does not ignore, named like `policy.names` (read only; the index and the directory walk are bounded by `listTimeoutMilliseconds`, an unreadable list throws). */
export function diskSweepListV1(worktree,policy=diskSweepPolicyV1){
 const specs=policy.names.map(name=>`:(glob)**/${name}`),out=[];
 for(const extra of [[],["-o","--exclude-standard"]]){
  const run=spawnSync("git",["-C",worktree,"ls-files","-z",...extra,"--",...specs],{maxBuffer:256*1024*1024,timeout:policy.listTimeoutMilliseconds});
  if(run.error!==undefined||run.status!==0)throw Error(`git ls-files failed: ${run.error?.message??run.status}`);
  out.push(...run.stdout.toString("utf8").split("\0").filter(name=>name!==""));
 }
 return diskSweepSelectV1(out,policy).sort(diskSweepCompareV1);
}

/** 📖️ The files of one worker through its gate verb `read`: `Map<path,{sha256,mtimeMs}>`, or `null` when it cannot be asked (a refusal, a timeout or a malformed answer). A path beyond a bound of the verb comes back in `rest` and is asked again, at most 16 turns. */
export async function diskSweepReadV1(input,entry,paths,policy=diskSweepPolicyV1){
 const got=new Map();
 let pending=[...paths];
 for(let turns=0;pending.length>0&&turns<16;turns++){
  if(input.signal?.aborted)return null;
  const batch=pending.splice(0,policy.readBatch),outcome=await input.call({peer:entry,verb:"read",args:[],directory:input.directory,timeoutSeconds:policy.readTimeoutSeconds,stdin:stream=>{stream.end(JSON.stringify({paths:batch}));}}),result=outcome?.answer?.result;
  if(outcome?.status!==0||result===undefined||!Array.isArray(result.rows))return null;
  for(const row of result.rows)if(typeof row.path==="string"&&isSha(row.sha256))got.set(row.path,{sha256:row.sha256,mtimeMs:row.mtimeMs});
  pending.push(...(result.rest??[]).filter(path=>typeof path==="string"));
 }
 return pending.length===0?got:null;
}

let listed;

/** 🧹️ One round. `input`: `worktree`, `storeRoot`, `self`, `roster` (usable roster entries), `call` (mesh call), `directory`, `audit(row)`, `nowMs`, `dryRun`, `signal`, `list(worktree,policy)`, `read(origin,paths)`, `ignored(paths)`, `history(storeRoot,paths)`, `log`, `policy`. Resolves to `{idle:true}` on a machine that is no coordinator, else `{idle:false,paths,workers,differing,requested,deferred,failed,reasons,rows,requests}`: the paths of the window, the workers asked, the differences found (worker and path), the republish requests written (one per path, its base is the stale content of the first worker), those that waited for the next round and the workers that did not answer. A dry run changes nothing. */
export async function diskSweepRoundV1(input){
 const policy=input.policy??diskSweepPolicyV1,nowMs=input.nowMs??Date.now(),started=Date.now();
 if(!policy.origins.includes(input.self))return {idle:true};
 const stateFile=join(input.worktree,policy.stateFile),state=readJson(stateFile)?.version===1?readJson(stateFile):{version:1,cursor:null,attempts:{}};
 if(listed===undefined||Date.now()-listed.atMs>policy.listTtlMilliseconds||input.list!==undefined)listed={atMs:Date.now(),paths:(input.list??diskSweepListV1)(input.worktree,policy)};
 const {window,next}=diskSweepWindowV1(listed.paths,state.cursor??null,policy.roundPaths);
 const stats={idle:false,paths:window.length,workers:0,differing:0,requested:0,deferred:0,failed:0,reasons:{},rows:[],requests:[]};
 const rows=stats.rows,count=reason=>{stats.reasons[reason]=(stats.reasons[reason]??0)+1;};
 const audit=(origin,outcome,notice,detail)=>{const entry={version:1,atMs:Date.now(),healer:input.self,peer:origin,action:policy.action,outcome,notice,detail};if(input.dryRun!==true)input.audit?.(entry);rows.push(entry);input.log?.(entry);};
 let ignoredSet;
 try{ignoredSet=(input.ignored??(paths=>heldReleaseIgnoredV1(input.worktree,paths)))(window);}catch(error){input.log?.({error:String(error.message??error)});ignoredSet=new Set(window);}
 const coordinator=new Map(window.map(path=>[path,heldReleaseCurrentV1(join(input.worktree,path),policy)]));
 const attemptsOf=path=>(state.attempts[path]??[]).filter(ms=>Number.isSafeInteger(ms)&&nowMs-ms<policy.windowMilliseconds);
 const judge=(path,worker,head,older=true)=>{const times=attemptsOf(path);return diskSweepVerdictV1({path,coordinator:coordinator.get(path),head,worker:worker.sha256,ageMilliseconds:Number.isFinite(worker.mtimeMs)?Math.max(0,Math.round(nowMs-worker.mtimeMs)):null,attempts:times.length,sinceMilliseconds:times.length===0?null:nowMs-Math.max(...times),ignored:ignoredSet.has(path),older},policy);};
 const found=[],others=input.roster.filter(entry=>entry.originId!==input.self),turn=Number.isSafeInteger(state.turn)?state.turn:0,order=others.length===0?[]:[...others.slice(turn%others.length),...others.slice(0,turn%others.length)];
 let cut=false,at=0;
 const worker=async()=>{
  while(at<order.length){
   if(input.signal?.aborted||Date.now()-started>policy.deadlineMilliseconds){cut=true;return;}
   const entry=order[at++],files=await (input.read??((origin,paths)=>diskSweepReadV1(input,entry,paths,policy)))(entry.originId,window);
   if(files===null){stats.failed++;continue;}
   stats.workers++;
   for(const path of window){
    const row=files.get(path);
    if(row===undefined)continue;
    const verdict=judge(path,row,coordinator.get(path));
    if(verdict==="equal")continue;
    if(verdict==="republish")found.push({origin:entry.originId,path,worker:row});else count(verdict);
   }
  }
 };
 await Promise.all(Array.from({length:Math.min(policy.concurrency,order.length)},worker));
 found.sort((left,right)=>diskSweepCompareV1(left.path,right.path)||(left.origin<right.origin?-1:1));
 stats.differing=found.length;
 const paths=[...new Set(found.map(item=>item.path))].slice(0,policy.maximumHistoryPaths),history=paths.length===0?new Map():(input.history??heldRestoreHistoryV1)(input.storeRoot,paths);
 const olderOf=(path,sha256)=>{const rows=history.get(path)??[],newest=rows.reduce((best,row)=>best===undefined||heldReleaseHlcCompareV1(row.hlc,best.hlc)>0?row:best,undefined);return newest!==undefined&&rows.some(row=>row.operation==="put"&&row.sha256===sha256&&heldReleaseHlcCompareV1(row.hlc,newest.hlc)<0);};
 const headOf=path=>{const newest=(history.get(path)??[]).reduce((best,row)=>best===undefined||heldReleaseHlcCompareV1(row.hlc,best.hlc)>0?row:best,undefined);return newest?.operation==="put"&&isSha(newest.sha256)?newest.sha256:null;};
 const waiting=paths.length===0?0:pendingAuthorityRequestsV1(input.worktree),requests=stats.requests,asked=new Set();
 for(const item of found){
  if(!paths.includes(item.path)){stats.deferred++;continue;}
  const verdict=judge(item.path,item.worker,headOf(item.path),olderOf(item.path,item.worker.sha256));
  if(verdict!=="republish"){count(verdict);continue;}
  if(asked.has(item.path))continue;
  if(requests.length>=policy.maximumRepublishes||waiting+requests.length>=policy.maximumRepublishPending||input.signal?.aborted){stats.deferred++;continue;}
  asked.add(item.path);
  const name=item.path.slice(item.path.lastIndexOf("/")+1),sha256=coordinator.get(item.path);
  requests.push({version:1,path:item.path,sha256,base:item.worker.sha256,hlc:`${nowMs}-000000-${input.self}`,origin:item.origin,atMs:nowMs});
  state.attempts[item.path]=[...attemptsOf(item.path),nowMs];
  stats.requested++;
  audit(item.origin,input.dryRun===true?"planned":"requested",diskSweepNoticeV1("disk-sweep.republish",{peer:item.origin,name,bytes:item.worker.bytes??0}),{path:item.path,sha256,from:item.worker.sha256,...input.dryRun===true?{dry:true}:{}});
 }
 if(input.dryRun!==true){
  if(requests.length>0)writeAuthorityBatchV1(input.worktree,requests);
  for(const path of Object.keys(state.attempts))if(attemptsOf(path).length===0)delete state.attempts[path];
  const temporary=`${stateFile}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
  mkdirSync(dirname(stateFile),{recursive:true});
  try{writeFileSync(temporary,`${JSON.stringify({version:1,turn:turn+1,cursor:cut&&stats.workers===0?state.cursor:next,attempts:state.attempts,atMs:nowMs})}\n`);renameSync(temporary,stateFile);}catch(error){rmSync(temporary,{force:true});throw error;}
 }
 return stats;
}
