import {mkdirSync,renameSync,writeFileSync} from "node:fs";
import {requireStoreOpenV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {dirname,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {journalReadV1,type JournalCursorV1,type JournalEventV1} from "../../📜️change-journal/🟦️.ts";
import {limitsFormatV1,limitsRunV1,type LimitsReportV1,type LimitsRowV1} from "../🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 📮️ What a machine publishes after its saves: when, how many changed Rust paths were looked at and the rows near or over a limit. */
export type LimitsPublishedV1=Readonly<{version:1;origin:string;atMs:number;paths:number;report:LimitsReportV1}>;
/** 🔌️ The seams of the watcher; tests replace them. */
export type LimitsWatchPortsV1=Readonly<{
 now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;
 journal?:(store:string,cursor:JournalCursorV1|undefined)=>Readonly<{events:readonly JournalEventV1[];cursor:JournalCursorV1}>;
 run?:(root:string,paths:readonly string[])=>Promise<LimitsReportV1>;
 publish?:(store:string,published:LimitsPublishedV1)=>void;
 notice?:(line:string)=>void;languages?:readonly ("en"|"de")[];
}>;
/** 🧠️ What a watcher remembers between steps: the journal cursor and the changed Rust paths still inside their quiet period with the time of the last save of each. */
export type LimitsWatchStateV1={cursor:JournalCursorV1|undefined;readonly pending:Map<string,number>};

const rules=policy.watch;

/** 🌱️ A fresh state: the initial read starts every origin at the end of its journal, so a start replays nothing. */
export const limitsWatchStateV1=():LimitsWatchStateV1=>({cursor:undefined,pending:new Map()});

/** 🦀️ Whether a changed path can alter a crate's closure: a Rust source or a manifest. */
export const limitsWatchedPathV1=(path:string):boolean=>path===rules.manifest||path.endsWith("/"+rules.manifest)||rules.extensions.some(extension=>path.endsWith(extension));

/** 📮️ Writes the published rows of a machine next to its other fleet records (`origins/<origin>/limits.json`), atomically. */
export function limitsPublishV1(store:string,published:LimitsPublishedV1):void{
 requireStoreOpenV1(store);
 const file=join(store,"v1","origins",published.origin,rules.file),temporary=file+"."+process.pid+".tmp";
 mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify(published));renameSync(temporary,file);
}

/** 👁️ One step: reads what this machine saved since the last step (own origin only, so a fleet does the work once per save and every machine its own), keeps the changed Rust paths until they were quiet for the declared time, then checks them in one pass, which measures every crate once however many of its files changed, publishes the near and over rows and tells the saver. Warn-only: a failed check is a notice, never an error that reaches the replica. */
export async function limitsWatchStepV1(request:Readonly<{root:string;origin:string;store:string}>,state:LimitsWatchStateV1,ports:LimitsWatchPortsV1={},limits:typeof policy=policy):Promise<readonly string[]>{
 const now=(ports.now??Date.now)(),notice=ports.notice??(()=>{}),languages=ports.languages??["en","de"];
 try{
  const read=(ports.journal??((store,cursor)=>journalReadV1(store,cursor)))(request.store,state.cursor);
  state.cursor=read.cursor;
  for(const event of read.events)if(event.origin===request.origin&&event.operation!=="delete"&&limitsWatchedPathV1(event.path))state.pending.set(event.path,Math.max(state.pending.get(event.path)??0,event.atMs));
  const due=[...state.pending].filter(([,atMs])=>now-atMs>=limits.watch.quietMilliseconds).map(([path])=>path).sort().slice(0,limits.watch.maximumPaths);
  if(!due.length)return [];
  for(const path of due)state.pending.delete(path);
  const report=await(ports.run??((root,paths)=>limitsRunV1(root,paths)))(request.root,due);
  const near=report.rows.filter((row:LimitsRowV1)=>row.status!=="ok");
  (ports.publish??limitsPublishV1)(request.store,{version:1,origin:request.origin,atMs:now,paths:due.length,report:{...report,rows:near}});
  if(near.length)for(const language of languages)for(const line of limitsFormatV1({...report,rows:near},language))notice(line);
  return due;
 }catch(error){
  notice(String((error as Error).message??error).slice(0,200));
  return [];
 }
}

/** 🔁️ The resident loop: a step every poll interval until the signal ends it; never throws. */
export async function limitsWatchV1(request:Readonly<{root:string;origin:string;store:string}>,ports:LimitsWatchPortsV1={},limits:typeof policy=policy):Promise<void>{
 const state=limitsWatchStateV1(),sleep=ports.sleep??(milliseconds=>sleepUnlessAborted(milliseconds,ports.signal));
 while(!ports.signal?.aborted){
  await limitsWatchStepV1(request,state,ports,limits);
  await sleep(limits.watch.pollSeconds*1000);
 }
}
