import {listOriginsV1,readEventSpansV1,readHeadV1,type FleetCursorV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";
import {blindPutVerdictV1,contentFirstSeenV1} from "../../🎣️tiers/🟦️.ts";
import {yieldingV1} from "../../🛡️resilience/⏳️yielding/🟦️.ts";

/** 🕳️ What the journal says of one put: `adopt`, `stale` or `publish` (`blindPutVerdictV1`), `hold` when the journal could not be read (nothing may be published then), and the newest put of the path (`null` without) that a register row can be taken from.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `BlindPutCase` */
export type BlindOutcomeV1=Readonly<{verdict:"adopt"|"publish"|"stale"|"hold";older:boolean;head:Readonly<{hlc:string;sha256:string;bytes:number;executable:boolean}>|null}>;

/** 🕳️ One put to ask the journal about. */
export type BlindItemV1=Readonly<{path:string;sha256:string;base:string|null;executable:boolean|null}>;

type Newest={hlc:string;sha:string|null;bytes:number;executable:boolean};
type Row={newest:Newest;events:[string,string|null,(string|null)?][]};
type Index={rows:Map<string,Row>;cursors:Map<string,FleetCursorV1>;building:Promise<void>|undefined;idleTimer:ReturnType<typeof setTimeout>|undefined};

const indexes=new Map<string,Index>(),prefix=16,idleMilliseconds=600_000,segmentsPerRead=8,eventsPerRead=20_000;
const shared=(path:string):boolean=>!path.startsWith(".git/")&&!path.startsWith(".cache/");

function take(index:Index,event:FleetEventV1):void{
 if(event.operation==="link"||!shared(event.path))return;
 const sha=event.operation==="put"?(event.sha256??"").slice(0,64):null,row=index.rows.get(event.path),next:Newest={hlc:event.hlc,sha,bytes:event.bytes??0,executable:event.executable===true};
 const short=sha===null?null:sha.slice(0,prefix);
 if(row===undefined){index.rows.set(event.path,{newest:next,events:[[next.hlc,short,event.operation==="delete"?event.base??null:null]]});return;}
 row.events.push([next.hlc,short,event.operation==="delete"?event.base??null:null]);
 if(next.hlc>row.newest.hlc)row.newest=next;
}

async function refresh(root:string,index:Index,signal?:AbortSignal):Promise<void>{
 const turn=yieldingV1();
 for(const origin of await listOriginsV1(root)){
  const head=await readHeadV1(root,origin);
  if(head===undefined)continue;
  let cursor=index.cursors.get(origin)??{segment:0,bytes:0};
  for(;;){
   signal?.throwIfAborted();
   const read=await readEventSpansV1(root,origin,cursor,segmentsPerRead,head,eventsPerRead,signal);
   for(const event of read.events){take(index,event);await turn();}
   const moved=read.cursor.segment!==cursor.segment||read.cursor.bytes!==cursor.bytes;
   cursor=read.cursor;index.cursors.set(origin,cursor);
   if(!moved)break;
   await new Promise<void>(done=>{setImmediate(done);});
  }
 }
}

/** 🕳️ Asks the journal of the store (every retained segment of every origin, read once and then only what was appended since, bounded in memory by one row per path) what each put is against the newest event of its path, independent of the register and the manifest of the replica: a put that equals the fleet head is `adopt`ed instead of published, an older content on no base over a newer head is `stale`. The index is dropped after ten idle minutes. Twin of `blind_put` in `../⚙️engine/📜️engine-history/🦀️.rs`.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `BlindPutCase` */
export async function blindOutcomesV1(storeRoot:string,items:readonly BlindItemV1[],signal?:AbortSignal):Promise<ReadonlyMap<string,BlindOutcomeV1>>{
 const outcomes=new Map<string,BlindOutcomeV1>();
 if(items.length===0)return outcomes;
 let index=indexes.get(storeRoot);
 if(index===undefined){index={rows:new Map(),cursors:new Map(),building:undefined,idleTimer:undefined};indexes.set(storeRoot,index);}
 const held=index;
 try{
  held.building??=refresh(storeRoot,held,signal).finally(()=>{held.building=undefined;});
  await held.building;
 }catch(error){
  if(signal?.aborted)throw error;
  for(const item of items)outcomes.set(item.path,{verdict:"hold",older:false,head:null});
  return outcomes;
 }
 clearTimeout(held.idleTimer);
 held.idleTimer=setTimeout(()=>{if(indexes.get(storeRoot)===held)indexes.delete(storeRoot);},idleMilliseconds);
 held.idleTimer.unref?.();
 for(const item of items){
  const row=held.rows.get(item.path);
  if(row===undefined){outcomes.set(item.path,{verdict:"publish",older:false,head:null});continue;}
  const short=item.sha256.slice(0,prefix),journal=row.events.map(([hlc,sha])=>hlc===row.newest.hlc?{hlc,sha256:sha,executable:row.newest.executable}:{hlc,sha256:sha});
  const verdict=blindPutVerdictV1(journal,short,item.base===null?null:item.base.slice(0,prefix),item.executable),newest=row.newest;
  outcomes.set(item.path,{verdict,older:row.events.some(([hlc,sha])=>hlc<row.newest.hlc&&sha===short),head:newest.sha===null?null:{hlc:newest.hlc,sha256:newest.sha,bytes:newest.bytes,executable:newest.executable}});
 }
 return outcomes;
}

/** 🕰️ The moment each content began (`contentFirstSeenV1`): the hlc of the first event of the last uninterrupted run of puts of the given content at the given path, `null` when the journal never carried it, absent from the answer when the journal cannot be read. A republish of unchanged content does not move it.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `ContentFirstSeenCase` */
export async function contentFirstSeenAtV1(storeRoot:string,items:readonly Readonly<{path:string;sha256:string}>[],signal?:AbortSignal):Promise<ReadonlyMap<string,string|null>>{
 const starts=new Map<string,string|null>();
 if(items.length===0)return starts;
 let index=indexes.get(storeRoot);
 if(index===undefined){index={rows:new Map(),cursors:new Map(),building:undefined,idleTimer:undefined};indexes.set(storeRoot,index);}
 const held=index;
 try{held.building??=refresh(storeRoot,held,signal).finally(()=>{held.building=undefined;});await held.building;}
 catch(error){if(signal?.aborted)throw error;return starts;}
 clearTimeout(held.idleTimer);
 held.idleTimer=setTimeout(()=>{if(indexes.get(storeRoot)===held)indexes.delete(storeRoot);},idleMilliseconds);
 held.idleTimer.unref?.();
 for(const item of items){
  const row=held.rows.get(item.path);
  starts.set(item.path,row===undefined?null:contentFirstSeenV1(row.events.map(([hlc,sha])=>({hlc,sha256:sha})),item.sha256.slice(0,prefix)));
 }
 return starts;
}

/** 🕳️ The rows of the journal of each given path as `[hlc, first 16 hex digits of the content or null for a delete]`, oldest first: what the re-apply check of the burst rule (`keptReapplyV1`) reads. A journal that cannot be read answers nothing for the path.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `KeptReapplyCase` */
export async function pathJournalsV1(storeRoot:string,paths:readonly string[],signal?:AbortSignal):Promise<ReadonlyMap<string,readonly (readonly [string,string|null,string|null])[]>>{
 const rows=new Map<string,readonly (readonly [string,string|null,string|null])[]>();
 if(paths.length===0)return rows;
 let index=indexes.get(storeRoot);
 if(index===undefined){index={rows:new Map(),cursors:new Map(),building:undefined,idleTimer:undefined};indexes.set(storeRoot,index);}
 const held=index;
 try{held.building??=refresh(storeRoot,held,signal).finally(()=>{held.building=undefined;});await held.building;}
 catch(error){if(signal?.aborted)throw error;return rows;}
 clearTimeout(held.idleTimer);
 held.idleTimer=setTimeout(()=>{if(indexes.get(storeRoot)===held)indexes.delete(storeRoot);},idleMilliseconds);
 held.idleTimer.unref?.();
 for(const path of paths){const row=held.rows.get(path);if(row!==undefined)rows.set(path,row.events.map(([hlc,sha,base])=>[hlc,sha,base??null] as const).sort((one,two)=>one[0]<two[0]?-1:one[0]>two[0]?1:0));}
 return rows;
}

/** 🕳️ Forgets the journal index of a store (tests and a closing replica). */
export function dropBlindJournalV1(storeRoot:string):void{
 const index=indexes.get(storeRoot);
 if(index!==undefined)clearTimeout(index.idleTimer);
 indexes.delete(storeRoot);
}
