/** 🩹️ The coordinator side release of held edits: a worker whose replica attests no publish code at the required level has its puts held (`.cache/f/held-stale.jsonl`, reason `publish-held`) and every later edit of the path chains on the held one, so nothing of it ever reaches the fleet. Every round the coordinator reads the new rows through a byte cursor, judges each with {@link heldReleaseVerdictV1} (the server still has the head the put was held against, the blob is in the store, the sender still has the content, the put is a real edit and no re-assertion of older content, nobody put the path later, the path is no lock file and not ignored) and writes the accepted content atomically into its own tree, where its daemon publishes it as an ordinary put. Bounded per round, cancellable, every action in the heal audit. Oracle: `🧪️tests/🐍️oracle/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 * @see ../🟨️.mjs
 */
import {createHash,randomBytes} from "node:crypto";
import {chmodSync,closeSync,existsSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import schemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ The held release schema. */
export const heldReleaseSchemaV1=schemaDocument;

/** 📐️ The held release policy (`Policy` of the schema). */
export const heldReleasePolicyV1=Object.freeze(heldReleaseSchemaV1.definitions.Policy.const);

/** 🗣️ A typed notice of the heal audit, both languages filled in. */
export function heldReleaseNoticeV1(key,params={}){
 const row=heldReleaseSchemaV1.definitions.Messages.const[key],strings=Object.fromEntries(Object.entries(params).map(([name,value])=>[name,String(value)]));
 const fill=text=>text.replace(/\{([a-z]+)\}/gu,(whole,name)=>strings[name]??whole);
 return {key,params:strings,en:fill(row.en),de:fill(row.de)};
}

/** 🚫️ Whether a path is never released: not a plain relative path, a lock file, or inside a closed prefix. */
export function heldReleaseExcludedV1(path,policy=heldReleasePolicyV1){
 if(typeof path!=="string"||path===""||path.startsWith("/")||path.includes("\0")||path.includes("\\")||path.split("/").some(part=>part===""||part==="."||part===".."))return true;
 const name=path.slice(path.lastIndexOf("/")+1);
 return policy.excludedNames.includes(name)||policy.excludedSuffixes.some(suffix=>name.endsWith(suffix))||policy.excludedPrefixes.some(prefix=>path.startsWith(prefix));
}

/** 🧾️ The journal events of held puts by `hlc`, from the segments of their origins in the store (`<store>/v1/origins/<origin>/segments/*.jsonl`): `{reassert,executable,bytes}` of each event that is a plain file put, nothing for a hlc without one. */
export function heldReleaseEventsV1(storeRoot,origin,hlcs){
 const found=new Map(),want=new Set(hlcs),directory=join(storeRoot,"v1","origins",origin,"segments");
 let names;try{names=readdirSync(directory).filter(name=>name.endsWith(".jsonl")).sort().reverse();}catch{return found;}
 for(const name of names){
  if(found.size===want.size)break;
  let text;try{text=readFileSync(join(directory,name),"utf8");}catch{continue;}
  for(const hlc of want){
   if(found.has(hlc))continue;
   const at=text.indexOf(`"hlc":"${hlc}"`);
   if(at<0)continue;
   const start=text.lastIndexOf("\n",at)+1,end=text.indexOf("\n",at),row=(()=>{try{return JSON.parse(text.slice(start,end<0?undefined:end));}catch{return undefined;}})();
   if(row?.hlc===hlc&&row.operation==="put"&&row.kind==="file"&&Number.isSafeInteger(row.bytes))found.set(hlc,{reassert:row.reassert===true,executable:row.executable===true,bytes:row.bytes});
  }
 }
 return found;
}

/** ⚖️ The verdict on one held put, a pure function shared with the Python oracle through the fixture: `release` or the first reason that forbids it (`defer`: only the sender could not be asked). */
export function heldReleaseVerdictV1(input,policy=heldReleasePolicyV1){
 if(input.operation!=="put")return "not-put";
 if(heldReleaseExcludedV1(input.path,policy))return "excluded";
 if(input.ignored)return "ignored";
 if(input.head===null)return "no-head";
 if(input.current===input.sha256)return "applied";
 if(input.current!==input.head)return "head-moved";
 if(input.superseded)return "superseded";
 if(input.event==="reassert")return "reassert";
 if(input.event==="missing")return "no-event";
 if(input.blob!=="ok")return "no-blob";
 if(input.sender==="changed")return "sender-changed";
 return input.sender==="unknown"?"defer":"release";
}

/** 🚫️ The verdicts of a held put that stays refused for good (a re-assertion of older content, no journal event, no blob, a sender that no longer holds it): its peers that applied it need the authority republish. */
export const heldReleaseRefusedV1=new Set(["reassert","no-event","no-blob","sender-changed"]);

const hlcKey=hlc=>{const [ms,sequence]=String(hlc).split("-");return [Number(ms)||0,Number(sequence)||0,String(hlc)];};
export const heldReleaseHlcCompareV1=(left,right)=>hlcCompare(left,right);
const hlcCompare=(left,right)=>{const a=hlcKey(left),b=hlcKey(right);return a[0]-b[0]||a[1]-b[1]||(a[2]<b[2]?-1:a[2]>b[2]?1:0);};
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
export const heldReleaseHashV1=bytes=>sha256Of(bytes);
const sha256Of=bytes=>createHash("sha256").update(bytes).digest("hex");
const isSha=value=>typeof value==="string"&&/^[0-9a-f]{64}$/u.test(value);

/** 📖️ The new rows of `held-stale.jsonl` behind the cursor: only whole lines, at most `maximumRowBytes`, a first run starts `initialTailBytes` before the end; a file shorter than the cursor (replaced) is read from the start. Resolves to the well formed `publish-held` puts inside the age window, the new cursor and the bytes still unread. */
export function heldReleaseReadRowsV1(file,cursor,nowMs,policy=heldReleasePolicyV1){
 let handle;
 try{handle=openSync(file,"r");}catch{return {rows:[],offset:cursor??0,pending:0};}
 try{
  const size=fstatSync(handle).size,first=cursor===undefined;
  let offset=first?Math.max(0,size-policy.initialTailBytes):cursor>size?0:cursor;
  const mid=first&&offset>0,length=Math.min(size-offset,policy.maximumRowBytes),buffer=Buffer.alloc(length),read=readSync(handle,buffer,0,length,offset),last=buffer.subarray(0,read).lastIndexOf(10);
  if(last<0)return {rows:[],offset,pending:size-offset};
  const rows=[],lines=buffer.subarray(0,last).toString("utf8").split("\n").slice(mid?1:0);
  for(const line of lines){
   if(!line.includes('"publish-held"'))continue;
   let row;try{row=JSON.parse(line);}catch{continue;}
   if(row?.version!==1||row.reason!=="publish-held"||row.operation!=="put"||!isSha(row.sha256)||typeof row.origin!=="string"||typeof row.path!=="string"||typeof row.hlc!=="string"||!Number.isSafeInteger(row.wallMs)||nowMs-row.wallMs>policy.maximumAgeMilliseconds)continue;
   rows.push({origin:row.origin,path:row.path,hlc:row.hlc,sha256:row.sha256,head:isSha(row.head)?row.head:null,wallMs:row.wallMs});
  }
  offset+=last+1;
  return {rows,offset,pending:size-offset};
 }finally{closeSync(handle);}
}

/** 🧮️ The candidates of a round, oldest first: the newest row per origin and path, and per path only the newest of all origins (`superseded` marks the older ones). */
export function heldReleaseCandidatesV1(rows){
 const latest=new Map();
 for(const row of rows){const key=`${row.origin}\0${row.path}`,found=latest.get(key);if(found===undefined||hlcCompare(found.hlc,row.hlc)<0)latest.set(key,row);}
 const newest=new Map();
 for(const row of latest.values()){const found=newest.get(row.path);if(found===undefined||hlcCompare(found.hlc,row.hlc)<0)newest.set(row.path,row);}
 return [...latest.values()].map(row=>({...row,superseded:newest.get(row.path)!==row})).sort((left,right)=>hlcCompare(left.hlc,right.hlc));
}

/** 🙈️ The paths git ignores (`check-ignore --no-index`, read only), resolved to a set; a failing git throws, so the caller refuses everything. */
export function heldReleaseIgnoredV1(worktree,paths,policy=heldReleasePolicyV1){
 const out=new Set();
 for(let at=0;at<paths.length;at+=policy.ignoreChunk){
  const chunk=paths.slice(at,at+policy.ignoreChunk),run=spawnSync("git",["-C",worktree,"check-ignore","--no-index","--stdin","-z"],{input:`${chunk.join("\0")}\0`,maxBuffer:64*1024*1024,timeout:60_000});
  if(run.error!==undefined||(run.status!==0&&run.status!==1))throw Error(`git check-ignore failed: ${run.error?.message??run.status}`);
  for(const name of run.stdout.toString("utf8").split("\0"))if(name!=="")out.add(name);
 }
 return out;
}

/** 📇️ What a sender holds: its sizes for the given paths through the `listing` verb of its gate, `null` when it cannot be asked. */
export async function heldReleaseListingV1(input,origin,paths,policy=heldReleasePolicyV1){
 const entry=input.roster.find(row=>row.originId===origin);
 if(entry===undefined)return null;
 const got=new Map();
 let pending=[...new Set(paths.map(path=>path.slice(0,Math.max(0,path.lastIndexOf("/")))))];
 for(let turns=0;pending.length>0&&turns<64;turns++){
  if(input.signal?.aborted)return null;
  const dirs=pending.splice(0,policy.listingDirectories),outcome=await input.call({peer:entry,verb:"listing",args:[],directory:input.directory,timeoutSeconds:policy.listingTimeoutSeconds,stdin:stream=>{stream.end(JSON.stringify({dirs}));}}),result=outcome?.answer?.result;
  if(outcome?.status!==0||result===undefined||!Array.isArray(result.rows))return null;
  pending.push(...(result.rest??[]));
  for(const row of result.rows)if(row.error===undefined)for(const [name,,bytes] of row.entries??[])got.set((row.dir===""?name:`${row.dir}/${name}`).normalize("NFC"),bytes);
 }
 return pending.length===0?got:null;
}

export const heldReleaseCurrentV1=(file,policy=heldReleasePolicyV1)=>{
 try{
  const stat=lstatSync(file);
  if(!stat.isFile()||stat.size>policy.maximumFileBytes)return "other";
  return sha256Of(readFileSync(file));
 }catch(error){return error?.code==="ENOENT"?null:"other";}
};
export const heldReleaseBlobFileV1=(storeRoot,sha)=>join(storeRoot,"v1","blobs",sha.slice(0,2),sha);

/** 🩹️ One round: reads the new rows, judges them and writes the accepted contents. `input`: `worktree`, `storeRoot`, `self`, `roster` (usable roster entries), `call` (mesh call), `directory`, `audit(row)`, `nowMs`, `dryRun`, `signal`, `ignored(paths)`, `listing(origin,paths)`, `log`, `policy`. Resolves to `{idle:true}` on a machine that is no coordinator, else `{idle:false,read,released,deferred,skipped,pending,perOrigin,reasons,planned,rows,refused}` (`refused`: the held puts that stay refused for good, `{origin,path,hlc,sha256,newer}` with `newer` the coordinator's content, which the restore round answers with an authority republish when the held put is the newest event of its path). A dry run changes nothing (no write, no cursor, no audit). */
export async function heldReleaseRoundV1(input){
 const policy=input.policy??heldReleasePolicyV1,nowMs=input.nowMs??Date.now(),started=Date.now();
 if(!policy.origins.includes(input.self))return {idle:true};
 const state=readJson(join(input.worktree,policy.stateFile)),cursor=state?.version===1&&Number.isSafeInteger(state.offset)?state.offset:undefined;
 const fresh=heldReleaseReadRowsV1(join(input.worktree,".cache","f","held-stale.jsonl"),cursor,nowMs,policy);
 const deferred=(state?.version===1&&Array.isArray(state.deferred)?state.deferred:[]).filter(row=>nowMs-row.firstMs<=policy.deferMilliseconds&&isSha(row.sha256)&&typeof row.path==="string");
 const firstOf=new Map(deferred.map(row=>[`${row.origin}\0${row.path}\0${row.hlc}`,row.firstMs]));
 const candidates=heldReleaseCandidatesV1([...deferred,...fresh.rows]),stats={read:fresh.rows.length,released:0,deferred:0,skipped:0,pending:fresh.pending,perOrigin:{},reasons:{}},planned=[],rows=[],keep=[],refused=[];
 const count=(origin,field)=>{const row=stats.perOrigin[origin]??={released:0,deferred:0,skipped:0};row[field]++;};
 const skip=(row,reason)=>{stats.skipped++;stats.reasons[reason]=(stats.reasons[reason]??0)+1;count(row.origin,"skipped");};
 const audit=(row,outcome,notice,detail)=>{const entry={version:1,atMs:Date.now(),healer:input.self,peer:row.origin,action:policy.action,outcome,notice,detail};if(input.dryRun!==true)input.audit?.(entry);rows.push(entry);input.log?.(entry);};
 let ignoredSet;
 try{ignoredSet=(input.ignored??(paths=>heldReleaseIgnoredV1(input.worktree,paths,policy)))(candidates.map(row=>row.path));}catch(error){input.log?.({error:String(error.message??error)});ignoredSet=new Set(candidates.map(row=>row.path));}
 const judged=[];
 for(const row of candidates){
  const file=join(input.worktree,row.path),current=heldReleaseExcludedV1(row.path,policy)?"other":heldReleaseCurrentV1(file,policy),blob=heldReleaseBlobFileV1(input.storeRoot,row.sha256);
  const base={operation:"put",path:row.path,sha256:row.sha256,head:row.head,current,blob:existsSync(blob)&&statSync(blob).size<=policy.maximumFileBytes?"ok":"missing",superseded:row.superseded,ignored:ignoredSet.has(row.path)};
  const verdict=heldReleaseVerdictV1({...base,sender:"has",event:"edit"},policy);
  if(verdict==="release")judged.push({row,base,file,blob});else{if(heldReleaseRefusedV1.has(verdict))refused.push({origin:row.origin,path:row.path,hlc:row.hlc,sha256:row.sha256,newer:row.head});skip(row,verdict);}
 }
 const byOrigin=new Map();
 for(const item of judged)byOrigin.set(item.row.origin,[...byOrigin.get(item.row.origin)??[],item]);
 const sizes=new Map(),events=new Map();
 for(const [origin,items] of byOrigin){
  if(input.signal?.aborted||Date.now()-started>policy.deadlineMilliseconds)break;
  events.set(origin,(input.events??heldReleaseEventsV1)(input.storeRoot,origin,items.map(item=>item.row.hlc)));
  sizes.set(origin,await (input.listing??((name,paths)=>heldReleaseListingV1(input,name,paths,policy)))(origin,items.map(item=>item.row.path)));
 }
 let released=0;
 for(const item of judged){
  const {row}=item,listing=sizes.get(row.origin),size=listing===undefined||listing===null?undefined:listing.get(row.path.normalize("NFC")),event=events.get(row.origin)?.get(row.hlc),expected=event?.bytes??-1;
  const sender=listing===undefined||listing===null?"unknown":size===expected?"has":"changed",blobBytes=existsSync(item.blob)?statSync(item.blob).size:-1;
  const verdict=events.has(row.origin)?heldReleaseVerdictV1({...item.base,blob:item.base.blob==="ok"&&blobBytes===expected?"ok":"missing",sender,event:event===undefined?"missing":event.reassert?"reassert":"edit"},policy):"defer";
  if(verdict==="defer"||(verdict==="release"&&(released>=policy.maximumReleases||input.signal?.aborted||Date.now()-started>policy.deadlineMilliseconds))){keep.push({...row,firstMs:firstOf.get(`${row.origin}\0${row.path}\0${row.hlc}`)??nowMs});stats.deferred++;count(row.origin,"deferred");continue;}
  if(verdict!=="release"){if(heldReleaseRefusedV1.has(verdict))refused.push({origin:row.origin,path:row.path,hlc:row.hlc,sha256:row.sha256,newer:row.head});skip(row,verdict);continue;}
  const name=row.path.slice(row.path.lastIndexOf("/")+1);
  if(input.dryRun===true){planned.push({origin:row.origin,path:row.path,sha256:row.sha256,hlc:row.hlc});released++;count(row.origin,"released");audit(row,"planned",heldReleaseNoticeV1("heal.release-held",{peer:row.origin,name,bytes:expected}),{path:row.path,sha256:row.sha256,head:row.head,hlc:row.hlc,dry:true});continue;}
  const stage=join(input.worktree,policy.stageDirectory,`${process.pid}.${randomBytes(6).toString("hex")}.tmp`);
  try{
   const content=readFileSync(item.blob);
   if(sha256Of(content)!==row.sha256)throw Error("the blob does not match its hash");
   if(heldReleaseCurrentV1(item.file,policy)!==row.head)throw Error("the file changed since it was judged");
   mkdirSync(dirname(stage),{recursive:true});
   writeFileSync(stage,content);
   {const mode=statSync(item.file).mode&0o777;chmodSync(stage,event.executable?mode|0o111:mode&~0o111);}
   if(heldReleaseCurrentV1(item.file,policy)!==row.head)throw Error("the file changed since it was judged");
   renameSync(stage,item.file);
   released++;stats.released++;count(row.origin,"released");planned.push({origin:row.origin,path:row.path,sha256:row.sha256,hlc:row.hlc});
   audit(row,"done",heldReleaseNoticeV1("heal.release-held",{peer:row.origin,name,bytes:content.length}),{path:row.path,sha256:row.sha256,head:row.head,hlc:row.hlc});
  }catch(error){
   rmSync(stage,{force:true});
   audit(row,"failed",heldReleaseNoticeV1("heal.release-held-failed",{peer:row.origin,name,error:String(error.message??error).slice(0,200)}),{path:row.path,sha256:row.sha256,head:row.head,hlc:row.hlc,reason:{en:String(error.message??error).slice(0,200),de:String(error.message??error).slice(0,200)}});
  }
 }
 if(input.dryRun===true)stats.released=planned.length;
 if(input.dryRun!==true){
  const totals={...state?.version===1&&state.released!==undefined?state.released:{}};
  for(const [origin,row] of Object.entries(stats.perOrigin))if(row.released>0)totals[origin]=(totals[origin]??0)+row.released;
  const file=join(input.worktree,policy.stateFile),temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
  mkdirSync(dirname(file),{recursive:true});
  try{writeFileSync(temporary,`${JSON.stringify({version:1,offset:fresh.offset,deferred:keep.slice(-policy.maximumDeferred),released:totals,atMs:nowMs})}\n`);renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}
 }
 return {idle:false,...stats,planned,rows,refused};
}
