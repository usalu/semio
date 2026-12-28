/** 🏃️ The tool check as one call for other code (a landing passes an overlay as view or its stage folders): findings, what of them the tree without the set already has, and on a `live` run who sent the file to repair. It reads only.
 * @see ../🟦️.ts
 * @see ../🔌️builder/🟦️.ts */
import {existsSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {TOOL_CHECK_POLICY_V1,toolAlreadyOnLiveV1,toolCheckV1,toolTextV1,type ToolFindingV1,type ToolViewV1} from "../🟦️.ts";
import {toolBuilderPortsV1,toolChangedSinceV1,toolReadLastGoodV1,toolViewV1} from "../🔌️builder/🟦️.ts";

/** ✉️ Who put the newest version of a path, and when. */
export type ToolSenderV1=Readonly<{origin:string;atMs:number}>;
/** 📮️ Looks up the senders of paths; a path nobody sent has no row. */
export type ToolSendersV1=(paths:readonly string[],signal?:AbortSignal)=>Promise<ReadonlyMap<string,ToolSenderV1>>;
/** 🧷️ One finding of a run. */
export type ToolReportedV1=ToolFindingV1&Readonly<{alreadyOnLive:boolean;sender?:ToolSenderV1}>;
/** 🎚️ One run: given `members` or everything `live` (put since the last good tools), on `view`, or on live below `stage` (several in order). */
export type ToolRunV1=Readonly<{root:string;language:"en"|"de";members?:readonly string[];live?:boolean;stage?:string|readonly string[];view?:ToolViewV1;signal?:AbortSignal;senders?:ToolSendersV1}>;
/** 📋️ What a run found; `counted` findings are the set's own, all of them when the view is live itself. */
export type ToolReportV1=Readonly<{findings:readonly ToolReportedV1[];counted:number;members:number;examined:readonly string[];seconds:number}>;

/** 🚫️ A check that did not run: the set has not passed. */
export class ToolNotRunV1 extends Error{}

/** 📒️ The senders from the last two journal segments of every origin of the fleet store; `undefined` on a machine without a store. */
export async function toolJournalSendersV1(root:string):Promise<ToolSendersV1|undefined>{
 let storeRoot:string|undefined;
 try{storeRoot=(JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {storeRoot?:string}).storeRoot;}catch{return undefined;}
 if(storeRoot===undefined||!existsSync(storeRoot))return undefined;
 const journal=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts")) as typeof import("../../../📒️journal/🟦️.ts");
 return async(paths,signal)=>{
  const wanted=new Set(paths),newest=new Map<string,Readonly<{hlc:string;origin:string}>>();
  for(const origin of await journal.listOriginsV1(storeRoot!)){
   signal?.throwIfAborted();
   const head=await journal.readHeadV1(storeRoot!,origin);
   if(head===undefined)continue;
   const {events}=await journal.readEventSpansV1(storeRoot!,origin,{segment:Math.max(0,head.segment-1),bytes:0},undefined,head,undefined,signal);
   for(const event of events)if(event.operation==="put"&&event.reassert!==true&&wanted.has(event.path)&&journal.winsV1(event.hlc,newest.get(event.path)?.hlc))newest.set(event.path,{hlc:event.hlc,origin});
  }
  return new Map([...newest].map(([path,row])=>[path,{origin:row.origin,atMs:journal.parseHlcV1(row.hlc).ms}]));
 };
}

/** 🚀️ Runs the check once, and a second time on live only for a view with findings (unchanged members cost nothing there). */
export async function runToolCheckV1(run:ToolRunV1):Promise<ToolReportV1>{
 const started=Date.now(),root=resolve(run.root),{language,signal}=run,stages=[run.stage??[]].flat();
 if((run.live===true)===(run.members!==undefined))throw new ToolNotRunV1(toolTextV1("usage",language));
 if(!existsSync(join(root,...TOOL_CHECK_POLICY_V1.implementationStore.split("/"))))throw new ToolNotRunV1(toolTextV1("noLastGood",language,{store:TOOL_CHECK_POLICY_V1.implementationStore}));
 const last=toolReadLastGoodV1(root);
 if(last.entries===0)throw new ToolNotRunV1(toolTextV1("noLastGood",language,{store:TOOL_CHECK_POLICY_V1.implementationStore}));
 const alone=run.view===undefined&&stages.length===0,view=run.view??toolViewV1(root,stages),members=run.members??toolChangedSinceV1(view,last);
 const check=async(on:ToolViewV1)=>toolCheckV1(members,on,last,await toolBuilderPortsV1(root,on,last,language,signal),signal);
 const {findings,examined}=await check(view);
 const marked=toolAlreadyOnLiveV1(findings,alone||!findings.length?findings:(await check(toolViewV1(root))).findings);
 let sent:ReadonlyMap<string,ToolSenderV1>=new Map();
 if(run.live===true&&marked.length)try{sent=await (run.senders??await toolJournalSendersV1(root))?.(marked.map(row=>row.path),signal)??sent;}catch{signal?.throwIfAborted();}
 const reported=marked.map(row=>{const sender=sent.get(row.path);return sender===undefined?row:{...row,sender};});
 return {findings:reported,counted:alone?reported.length:reported.filter(row=>!row.alreadyOnLive).length,members:members.length,examined,seconds:Math.round((Date.now()-started)/100)/10};
}
