/** 📡️ A landing reports success only once the replica of this machine took every applied file as an edit: a file it holds or never publishes stays on this machine alone, and its drift audit may put the older head back.
 * @see ./🧬️schema/🔣️.json */
import {resolve} from "node:path";
import {listOriginsV1,readEventsV1,readHeadV1,type FleetCursorV1,type FleetEventV1} from "../../../../🤝️shared-worktree/📒️journal/🟦️.ts";
import {compileIgnoreV1,sharedV1} from "../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import {openConflictsV1} from "../../../../🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {landHashV1,landReadLiveBytesV1,readLandPolicyV1,type LandEntryV1,type LandPolicyV1} from "../🟦️.ts";

export type LandPublishEntryV1=Pick<LandEntryV1,"path"|"op"|"base"|"after">;
export type LandPublishEventV1=Readonly<{path:string;operation:"put"|"delete"|"link";sha256?:string|null}>;
export type LandPendingV1=Readonly<{path:string;reason:"held"|"unpublished"}>;
export type LandPublicationV1=Readonly<{published:readonly string[];pending:readonly LandPendingV1[]}>;
/** 📍️ Where the journals of the fleet ended before the apply. */
export type LandPublishMarkV1=Readonly<{storeRoot:string;cursors:Map<string,FleetCursorV1>}>;
export type LandPublishPortsV1=Readonly<{signal?:AbortSignal;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;report?:(published:number,total:number)=>void}>;

/** 🧮️ The verdict of one look: which of the shared, changed paths the replica published and why each other one is still pending. */
export function landPublicationV1(input:Readonly<{entries:readonly LandPublishEntryV1[];events:readonly LandPublishEventV1[];held:ReadonlySet<string>;live:(path:string)=>string|null;shared:(path:string)=>boolean}>):LandPublicationV1{
 const published:string[]=[],pending:LandPendingV1[]=[];
 for(const entry of input.entries){
  if(entry.base===entry.after||!input.shared(entry.path))continue;
  const now=input.live(entry.path);
  if(input.events.some(event=>{if(event.path!==entry.path)return false;const content=event.operation==="delete"?null:event.sha256;return content===entry.after||content===now;}))published.push(entry.path);
  else pending.push({path:entry.path,reason:input.held.has(entry.path)?"held":"unpublished"});
 }
 return {published,pending};
}

const textOf=(path:string):string|undefined=>{const bytes=landReadLiveBytesV1(path);return bytes===null?undefined:new TextDecoder().decode(bytes);};

/** 📍️ Notes the journal ends before an apply; `undefined` for a checkout without a replica, which has nothing to publish to. */
export async function landPublishMarkV1(root:string):Promise<LandPublishMarkV1|undefined>{
 const machine=textOf(resolve(root,".cache","f","machine.json"));
 if(machine===undefined)return undefined;
 const {storeRoot}=JSON.parse(machine) as {storeRoot:string},cursors=new Map<string,FleetCursorV1>();
 for(const origin of await listOriginsV1(storeRoot)){const head=await readHeadV1(storeRoot,origin);if(head)cursors.set(origin,{segment:head.segment,bytes:head.bytes});}
 return {storeRoot,cursors};
}

const pause=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise(done=>{const end=():void=>{clearTimeout(timer);signal?.removeEventListener("abort",end);done();},timer=setTimeout(end,milliseconds);signal?.addEventListener("abort",end,{once:true});});

/** ⏳️ Reads what the journals gained since the mark until every path is published, the bound passed or the run is cancelled; the applied files stay either way. */
export async function landAwaitPublishedV1(root:string,entries:readonly LandPublishEntryV1[],mark:LandPublishMarkV1,ports:LandPublishPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<LandPublicationV1>{
 const now=ports.now??Date.now,sleep=ports.sleep??pause,end=now()+limits.publication.timeoutMilliseconds,ignore=compileIgnoreV1(textOf(resolve(root,".gitignore"))??""),paths=new Set(entries.map(entry=>entry.path)),events:FleetEventV1[]=[],cursors=new Map(mark.cursors);
 let said=-1,saidAt=0;
 for(;;){
  for(const origin of await listOriginsV1(mark.storeRoot)){
   const read=await readEventsV1(mark.storeRoot,origin,cursors.get(origin));
   for(const event of read.events)if(paths.has(event.path))events.push(event);
   cursors.set(origin,read.cursor);
  }
  const held=new Set([...openConflictsV1(root).values()].filter(row=>row.held).map(row=>row.path));
  const verdict=landPublicationV1({entries,events,held,live:path=>{const bytes=landReadLiveBytesV1(resolve(root,path));return bytes===null?null:landHashV1(bytes);},shared:path=>sharedV1(path,false,ignore)});
  if(verdict.pending.length===0||now()>=end||ports.signal?.aborted)return verdict;
  if(verdict.published.length!==said||now()-saidAt>=limits.publication.progressMilliseconds){said=verdict.published.length;saidAt=now();ports.report?.(said,said+verdict.pending.length);}
  await sleep(limits.publication.pollMilliseconds,ports.signal);
 }
}
