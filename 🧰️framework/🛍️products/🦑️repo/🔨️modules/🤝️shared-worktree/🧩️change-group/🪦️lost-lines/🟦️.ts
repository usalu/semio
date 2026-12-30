/** 🪦️ Lost lines: a put written on a version that was not current, whose content lacks lines the current version had added. The verdict is pure; the audit reads the blobs of the store by hash and never writes.
 * A missing line can also have been removed on purpose: a finding asks a person to look, it restores nothing.
 * @see ./🧬️schema/🔣️.json */
import {readdir,readFile} from "node:fs/promises";
import {join} from "node:path";
import {blobPathV1,storePathsV1} from "../../📒️journal/🟦️.ts";
import {mergeBytesLimitV1,mergeTextV1} from "../../🔁️replica/🔀️merge/🟦️.ts";
import {journalIndexV1,type JournalIndexV1,type JournalPutV1} from "../📇️journal-index/🟦️.ts";

/** ⚖️ `none`: written on the current version, or equal to it. `merged`: no line is missing at the head (`dropped` counts the lines the put itself lacked). `lost`: `lines` are still missing, `merge` says what the three-way merge would have given. `unknown`: it cannot be told, also when the version written on is older than the stored journals. */
export type LostVerdictV1=
 |Readonly<{kind:"none"}>
 |Readonly<{kind:"merged";dropped:number;merge:"clean"|"conflict"|null}>
 |Readonly<{kind:"lost";dropped:number;lines:readonly string[];merge:"clean"|"conflict"}>
 |Readonly<{kind:"unknown";reason:"blob-missing"|"binary"|"too-large"|"base-unjournaled"}>;

/** 🔎️ One suspect put of the audit with the version it replaced and the current one. */
export type LostRowV1=Readonly<{path:string;put:JournalPutV1;prior:JournalPutV1;head:JournalPutV1;verdict:LostVerdictV1}>;

/** 🕳️ One finding, identified by path and hlc of the overwriting put. */
export type LostFindingV1=Readonly<{path:string;hlc:string;origin:string;priorOrigin:string;priorHlc:string;base:string|null;prior:string;own:string;lines:readonly string[];merge:"clean"|"conflict"}>;

/** 📣️ One event of the findings fold. */
export type LostEventV1=Readonly<{version:1;event:"lines-lost";atMs:number}&LostFindingV1>|Readonly<{version:1;event:"lines-settled";atMs:number;path:string;hlc:string}>;

/** 🧵️ The lines that count: trimmed, at least four characters, each once (the rule of `droppedLinesV1` in `🎣️tiers`).
 * @see ../../🎣️tiers/🟦️.ts */
export const significantLinesV1=(bytes:Uint8Array):ReadonlySet<string>=>new Set(Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("utf8").split("\n").map(line=>line.trim()).filter(line=>line.length>3));

/** 🤨️ Whether a put needs a look: its base is not the content of its predecessor and its content is not the predecessor's. A predecessor without content added nothing. */
export const suspectPutV1=(put:JournalPutV1,prior:JournalPutV1|undefined):prior is JournalPutV1=>put.operation==="put"&&prior?.operation==="put"&&put.base!==prior.sha256&&put.sha256!==prior.sha256;

const empty=new Uint8Array(0);

/** ⚖️ The verdict on one put. `head` is the current content hash of the path (`null`: the file is gone), `content` answers the bytes of a hash or `undefined` when the store no longer has them; `journaled` is false when the journals no longer reach back to the base, so the predecessor cannot be vouched for. */
export function lostVerdictV1(put:JournalPutV1,prior:JournalPutV1|undefined,head:string|null,content:(sha256:string)=>Uint8Array|undefined,journaled=true):LostVerdictV1{
 if(!suspectPutV1(put,prior))return {kind:"none"};
 const bytes=[prior.sha256!,put.sha256!].map(content),base=put.base===null?empty:content(put.base),current=head===null?empty:content(head);
 const missing={kind:"unknown",reason:"blob-missing"} as const;
 const odd=(all:readonly Uint8Array[])=>all.some(side=>side.byteLength>mergeBytesLimitV1)?"too-large" as const:all.some(side=>side.includes(0))?"binary" as const:undefined;
 const [theirs,ours]=bytes;
 if(theirs===undefined||ours===undefined)return missing;
 const early=odd([theirs,ours]);
 if(early)return {kind:"unknown",reason:early};
 const own=significantLinesV1(ours),lacking=[...significantLinesV1(theirs)].filter(line=>!own.has(line));
 if(lacking.length===0)return {kind:"merged",dropped:0,merge:null};
 if(base===undefined||current===undefined)return missing;
 const late=odd([base,current]);
 if(late)return {kind:"unknown",reason:late};
 const before=significantLinesV1(base),dropped=lacking.filter(line=>!before.has(line));
 if(dropped.length===0)return {kind:"merged",dropped:0,merge:null};
 if(!journaled)return {kind:"unknown",reason:"base-unjournaled"};
 const now=significantLinesV1(current),lines=dropped.filter(line=>!now.has(line)),merge=mergeTextV1(base,ours,theirs).clean?"clean" as const:"conflict" as const;
 return lines.length===0?{kind:"merged",dropped:dropped.length,merge}:{kind:"lost",dropped:dropped.length,lines,merge};
}

/** 🧱️ The bytes of a blob of the store, `undefined` when it is gone. */
export const storeBlobReaderV1=(storeRoot:string)=>async(sha256:string):Promise<Uint8Array|undefined>=>{
 try{return await readFile(blobPathV1(storeRoot,sha256));}catch(error){if((error as {code?:string}).code==="ENOENT")return undefined;throw error;}
};

const cacheBytes=64*1024*1024,batch=64;

/** ✂️ Whether an origin's journal no longer begins at its first segment (or cannot be listed): versions older than what is left are not known. */
export async function reclaimedJournalsV1(storeRoot:string):Promise<boolean>{
 const {origins}=storePathsV1(storeRoot);
 for(const origin of await readdir(origins)){
  let names:string[];
  try{names=await readdir(join(origins,origin,"segments"));}catch(error){if(["ENOENT","ENOTDIR"].includes((error as {code?:string}).code??""))continue;return true;}
  const first=names.filter(name=>name.endsWith(".jsonl")&&!name.startsWith("._")).sort()[0];
  if(first!==undefined&&Number.parseInt(first,10)>0)return true;
 }
 return false;
}

/** 🔬️ Looks at every put since a time whose base was not current. The predecessor is the event with the greatest smaller hlc on the path, so the index must hold every stored segment (`auditStoreV1`); `reclaimed` says whether older segments are gone. */
export async function auditLostLinesV1(index:JournalIndexV1,blob:(sha256:string)=>Promise<Uint8Array|undefined>,options:Readonly<{sinceMs:number;reclaimed?:boolean;signal?:AbortSignal;progress?:(done:number,total:number)=>void}>):Promise<readonly LostRowV1[]>{
 const suspects:(Omit<LostRowV1,"verdict">&{journaled:boolean})[]=[];
 for(const path of index.paths(options.sinceMs)){
  const history=index.history(path),head=history[history.length-1]!;
  for(let at=1;at<history.length;at++){
   const put=history[at]!,prior=history[at-1]!;
   if(Number(put.hlc.slice(0,13))>=options.sinceMs&&suspectPutV1(put,prior))suspects.push({path,put,prior,head,journaled:!options.reclaimed||put.base===null||history.slice(0,at).some(earlier=>earlier.sha256===put.base)});
  }
 }
 suspects.sort((left,right)=>left.put.hlc<right.put.hlc?-1:left.put.hlc>right.put.hlc?1:0);
 const cache=new Map<string,Uint8Array|undefined>(),rows:LostRowV1[]=[];
 const current=(head:JournalPutV1):string|null=>head.operation==="put"?head.sha256:null;
 let held=0;
 for(let from=0;from<suspects.length;from+=batch){
  options.signal?.throwIfAborted();
  const part=suspects.slice(from,from+batch),wanted=new Set(part.flatMap(({put,prior,head})=>[put.base,put.sha256,prior.sha256,current(head)]).filter((sha256):sha256 is string=>sha256!==null&&!cache.has(sha256)));
  await Promise.all([...wanted].map(async sha256=>{const bytes=await blob(sha256);held+=bytes?.byteLength??0;cache.set(sha256,bytes);}));
  for(const {journaled,...suspect} of part)rows.push({...suspect,verdict:lostVerdictV1(suspect.put,suspect.prior,current(suspect.head),sha256=>cache.get(sha256),journaled)});
  if(held>cacheBytes){cache.clear();held=0;}
  options.progress?.(rows.length,suspects.length);
  await new Promise<void>(done=>setImmediate(done));
 }
 return rows;
}

/** 🏪️ The audit of a whole store: indexes every stored segment, however old, so that each predecessor is the true one. */
export async function auditStoreV1(storeRoot:string,options:Readonly<{sinceMs:number;signal?:AbortSignal;progress?:(done:number,total:number)=>void;indexed?:(events:number)=>void}>):Promise<Readonly<{rows:readonly LostRowV1[];complete:boolean;index:JournalIndexV1}>>{
 const index=journalIndexV1(storeRoot,{horizonMs:Number.MAX_SAFE_INTEGER}),read=await index.refresh(options.signal);
 options.indexed?.(read.events);
 const rows=await auditLostLinesV1(index,storeBlobReaderV1(storeRoot),{...options,reclaimed:await reclaimedJournalsV1(storeRoot)});
 return {rows,complete:read.complete,index};
}

const keyOf=(finding:Readonly<{path:string;hlc:string}>):string=>`${finding.hlc} ${finding.path}`;

/** 🗂️ The open findings, one per path and hlc: the fold of the events. */
export function foldLostLinesV1(events:readonly LostEventV1[]):ReadonlyMap<string,LostFindingV1>{
 const open=new Map<string,LostFindingV1>();
 for(const event of events){
  if(event.event==="lines-settled"){open.delete(keyOf(event));continue;}
  const {version:_version,event:_event,atMs:_atMs,...finding}=event;
  open.set(keyOf(finding),finding);
 }
 return open;
}

/** 📣️ The events one audit adds to what is already open: new or changed findings, and those whose lines are back. A put that cannot be judged keeps its finding. */
export function lostEventsV1(open:ReadonlyMap<string,LostFindingV1>,rows:readonly LostRowV1[],atMs:number):readonly LostEventV1[]{
 const events:LostEventV1[]=[];
 for(const {path,put,prior,verdict} of rows){
  const known=open.get(keyOf({path,hlc:put.hlc}));
  if(verdict.kind==="merged"&&known)events.push({version:1,event:"lines-settled",atMs,path,hlc:put.hlc});
  if(verdict.kind==="lost"&&known?.lines.join("\n")!==verdict.lines.join("\n"))events.push({version:1,event:"lines-lost",atMs,path,hlc:put.hlc,origin:put.origin,priorOrigin:prior.origin,priorHlc:prior.hlc,base:put.base,prior:prior.sha256!,own:put.sha256!,lines:verdict.lines,merge:verdict.merge});
 }
 return events;
}
