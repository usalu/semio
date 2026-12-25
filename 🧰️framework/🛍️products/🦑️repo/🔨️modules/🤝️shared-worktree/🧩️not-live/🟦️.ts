/** 🙈️ The finding "your edit is not live": the replica refuses another machine's put as stale and records it only on each receiving machine, so the author keeps a text nobody else has. The relay machine of a group reads the bounded tail of its refusal log, keeps the young refusals whose content is still not live and whose author has not published the path again, reports one fleet blocker per path and notes the author machine once per path and hlc.
 * @see ./🧬️schema/🔣️.json
 * @see ./📖️texts/🔣️.json
 * @see ../🔁️replica/⚙️engine/🦀️.rs `hold_stale_puts` */
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {closeSync,fstatSync,mkdirSync,openSync,readFileSync,readSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readFleetMachineV1} from "../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../📮️agent-mesh/🛰️service/🟦️.ts";
import {Blockers,type ReportRequest} from "../../🚧️blockers/🟦️.ts";
import {readEventSpansV1,readHeadV1} from "../📒️journal/🟦️.ts";
import topology from "../🗺️topology/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const NOT_LIVE_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
const policy=NOT_LIVE_POLICY_V1;

/** 🧾️ One audited held put of the engine. */
export type HeldRowV1=Readonly<{version:1;wallMs:number;origin:string;hlc:string;path:string;sha256:string;base?:string|null;head:string;reason?:string}>;
/** 🙈️ One path whose refused content is not live. */
export type NotLiveV1=Readonly<{path:string;origin:string;hlc:string;sha256:string;winner:Readonly<{sha256:string;origin:string|null}>;live:string|null;sinceMs:number;winnerIsLive:boolean}>;
/** ✍️ One put of an author's journal. */
export type LaterPutV1=Readonly<{origin:string;path:string;hlc:string;sha256:string}>;
export type NotLiveStateV1={version:1;open:Record<string,{row:HeldRowV1;blocker?:string;reported?:string;noted?:string}>;settled:Record<string,string>};
/** 🔌️ The effects of one turn. */
export type NotLivePortsV1=Readonly<{tail():string;live(path:string):string|null;puts(wanted:readonly NotLiveV1[]):Promise<readonly LaterPutV1[]>;now():number;load():NotLiveStateV1;save(state:NotLiveStateV1):void;report(request:ReportRequest):string;resolve(blocker:string,resolution:string):void;send(to:string,key:string,en:string,de:string):Promise<"sent"|"already"|"unreachable">}>;
export type NotLiveTurnV1=Readonly<{open:number;reported:number;notes:number;settled:number;failed:number}>;

type Language="en"|"de";
const fill=(language:Language,key:keyof typeof texts.en,values:Readonly<Record<string,string|number>>={}):string=>texts[language][key].replace(/\{(\w+)\}/gu,(all,name:string)=>String(values[name]??all));
const both=(key:keyof typeof texts.en,values:Readonly<Record<string,string|number>>={}):string=>`${fill("en",key,values)} / ${fill("de",key,values)}`;
const byBytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const digest=(data:string|Uint8Array):string=>createHash("sha256").update(data).digest("hex");
const hex=/^[0-9a-f]{64}$/u,short=(sha:string):string=>sha.slice(0,12);

/** 📖️ At most `maximumBytes` of the end of a file, from the first whole line on; missing or unreadable is empty. */
export function readTailV1(file:string,maximumBytes:number=policy.maximumTailBytes):string{
 let handle:number|undefined;
 try{
  handle=openSync(file,"r");
  const size=fstatSync(handle).size,start=Math.max(0,size-maximumBytes),from=Math.max(0,start-1),buffer=Buffer.alloc(size-from);
  const text=buffer.subarray(0,readSync(handle,buffer,0,buffer.length,from));
  return text.subarray(start>0?(text.indexOf(10)+1||text.length):0).toString("utf8");
 }catch{return "";}finally{if(handle!==undefined)closeSync(handle);}
}

/** 📜️ The rows of a log text; torn or foreign lines are skipped. */
export function parseHeldRowsV1(text:string):HeldRowV1[]{
 const rows:HeldRowV1[]=[];
 for(const line of text.split("\n")){
  if(line==="")continue;
  try{const row=JSON.parse(line) as HeldRowV1;if(row.version===1&&Number.isSafeInteger(row.wallMs)&&[row.origin,row.hlc,row.path,row.head].every(value=>typeof value==="string"&&value!=="")&&hex.test(row.sha256))rows.push(row);}catch{}
 }
 return rows;
}

/** 🧮️ Per path the newest `stale-writer` refusal whose content is neither the live one nor a later head, ordered by the bytes of the path. A path not yet `open` is left out once its refusal is `maximumAgeMilliseconds` old. A path is left out when its author moved on: a later put of the author's journal, `putSettleMilliseconds` old, that the log does not refuse and whose content is not the refused one. */
export function notLiveV1(rows:readonly HeldRowV1[],live:(path:string)=>string|null,now:number,puts:readonly LaterPutV1[]=[],open:ReadonlySet<string>=new Set()):NotLiveV1[]{
 const paths=new Map<string,HeldRowV1[]>();
 for(const row of rows){const held=paths.get(row.path);if(held===undefined)paths.set(row.path,[row]);else held.push(row);}
 const found:NotLiveV1[]=[];
 for(const [path,all] of paths){
  let newest:HeldRowV1|undefined;
  for(const row of all)if(row.reason===policy.reason&&(newest===undefined||row.hlc>newest.hlc||row.hlc===newest.hlc&&row.wallMs>=newest.wallMs))newest=row;
  if(newest===undefined)continue;
  const {hlc,sha256,head,origin}=newest,sinceMs=Math.min(...all.filter(row=>row.reason===policy.reason&&row.hlc===hlc).map(row=>row.wallMs));
  if(!open.has(path)&&now-sinceMs>=policy.maximumAgeMilliseconds)continue;
  if(all.some(row=>row.head===sha256&&row.wallMs>=sinceMs))continue;
  if(puts.some(put=>put.origin===origin&&put.path===path&&put.hlc>hlc&&put.sha256!==sha256&&Number.parseInt(put.hlc,10)<=now-policy.putSettleMilliseconds&&!all.some(row=>row.hlc===put.hlc)))continue;
  const current=live(path);
  if(current===sha256)continue;
  found.push({path,origin,hlc,sha256,winner:{sha256:head,origin:all.find(row=>row.sha256===head)?.origin??null},live:current,sinceMs,winnerIsLive:current===head});
 }
 return found.sort((left,right)=>byBytes(left.path,right.path));
}

const values=(language:Language,entry:NotLiveV1):Record<string,string>=>({path:entry.path,origin:entry.origin,hlc:entry.hlc,yours:short(entry.sha256),winner:short(entry.winner.sha256),winnerOrigin:entry.winner.origin??fill(language,"unknownOrigin"),since:new Date(entry.sinceMs).toISOString(),live:entry.winnerIsLive?fill(language,"winnerLive"):entry.live===null?fill(language,"gone"):fill(language,"movedOn",{sha:short(entry.live)})});
const filled=(key:"detail"|"suggestion"|"summary",entry:NotLiveV1,extra:Readonly<Record<string,string>>={}):string=>(["en","de"] as const).map(language=>fill(language,key,{...values(language,entry),...extra})).join(" / ");

/** 📮️ The fleet blocker of one path: the summary holds the path and its key, so the fingerprint stays one per path. */
export const notLiveRequestV1=(entry:NotLiveV1):ReportRequest=>({agent:policy.agent,summary:filled("summary",entry,{key:digest(entry.path).slice(0,16)}),detail:filled("detail",entry),category:policy.category,severity:policy.severity,area:policy.area,suggestion:{summary:filled("suggestion",entry),kind:policy.suggestionKind,scope:policy.scope},evidence:[policy.logPath]});

/** ✉️ The note to one author about the first of its paths that fit one message, and the key that sends it once. */
export function notLiveNoteV1(entries:readonly NotLiveV1[]):Readonly<{entries:readonly NotLiveV1[];key:string;en:string;de:string}>{
 const text=(language:Language,part:readonly NotLiveV1[])=>[fill(language,"note"),...part.map(entry=>fill(language,"line",values(language,entry)))].join("\n");
 let part=entries.slice(0,policy.maximumFilesPerNote);
 while(part.length>1&&text("en",part).length+text("de",part).length+1>policy.maximumNoteCharacters)part=part.slice(0,-1);
 return {entries:part,key:digest(part.map(entry=>`${entry.origin}\n${entry.path}\n${entry.hlc}`).join("\n")).slice(0,16),en:text("en",part),de:text("de",part)};
}

/** 🔁️ One turn: settles the paths that are live again, reports new refusals and notes their authors; what does not fit the bounds or fails waits for the next turn. */
export async function notLiveTurnV1(ports:NotLivePortsV1):Promise<NotLiveTurnV1>{
 const state=ports.load(),tail=parseHeldRowsV1(ports.tail()),rows=[...Object.values(state.open).map(held=>held.row),...tail];
 const now=ports.now(),open=new Set(Object.keys(state.open)),seen=new Map<string,string|null>();
 const live=(path:string)=>{if(!seen.has(path))seen.set(path,ports.live(path));return seen.get(path)!;};
 const unsettled=(puts:readonly LaterPutV1[])=>notLiveV1(rows,live,now,puts,open).filter(entry=>!(entry.hlc<=(state.settled[entry.path]??"")));
 const entries=unsettled(await ports.puts(unsettled([])));
 const current=new Set(entries.map(entry=>entry.path)),logged=new Set(tail.map(row=>row.path));
 let reported=0,notes=0,settled=0,failed=0;
 for(const path of Object.keys(state.settled))if(!logged.has(path))delete state.settled[path];
 for(const [path,held] of Object.entries(state.open)){
  if(current.has(path)||settled>=policy.maximumReportsPerTurn)continue;
  try{if(held.blocker!==undefined)ports.resolve(held.blocker,both("resolution"));state.settled[path]=held.row.hlc;delete state.open[path];settled++;}catch{failed++;}
 }
 for(const entry of entries){
  const before=state.open[entry.path];
  state.open[entry.path]={...before,row:{version:1,wallMs:entry.sinceMs,origin:entry.origin,hlc:entry.hlc,path:entry.path,sha256:entry.sha256,head:entry.winner.sha256,reason:policy.reason}};
 }
 for(const entry of entries){
  const held=state.open[entry.path]!;
  if(held.reported===entry.hlc||reported>=policy.maximumReportsPerTurn)continue;
  try{held.blocker=ports.report(notLiveRequestV1(entry));held.reported=entry.hlc;reported++;}catch{failed++;}
 }
 const authors=Map.groupBy(entries.filter(entry=>state.open[entry.path]!.noted!==entry.hlc),entry=>entry.origin);
 for(const [origin,waiting] of authors){
  if(notes>=policy.maximumNotesPerTurn)break;
  const note=notLiveNoteV1(waiting);
  try{
   const outcome=await ports.send(origin,note.key,note.en,note.de);
   if(outcome==="unreachable")continue;
   for(const entry of note.entries)state.open[entry.path]!.noted=entry.hlc;
   if(outcome==="sent")notes++;
  }catch{failed++;}
 }
 ports.save(state);
 return {open:entries.length,reported,notes,settled,failed};
}

/** 🛰️ Whether this machine reports for its group: the relay receives every author's puts. */
export const notLiveReporterV1=(machine:Readonly<{originId:string;group:string}>|undefined):boolean=>topology.groups.some(group=>group.id===machine?.group&&group.roles.relay===machine.originId);

/** 📄️ The digest of the live file of a path, null when it is no readable file. */
export function liveDigestV1(root:string,path:string):string|null{
 try{const file=join(root,path);return statSync(file).isFile()?digest(readFileSync(file)):null;}catch{return null;}
}

/** 📒️ The later puts of the wanted paths in their authors' journals of the store, read from the segment that reaches back to the oldest wanted refusal. */
export async function laterPutsV1(store:string,wanted:readonly NotLiveV1[]):Promise<LaterPutV1[]>{
 const found:LaterPutV1[]=[];
 for(const [origin,entries] of Map.groupBy(wanted,entry=>entry.origin)){
  const head=await readHeadV1(store,origin);
  if(head===undefined)continue;
  const oldest=entries.reduce((least,entry)=>entry.hlc<least?entry.hlc:least,entries[0]!.hlc),paths=new Set(entries.map(entry=>entry.path));
  let segment=head.segment;
  for(;segment>0;segment--){
   const first=(await readEventSpansV1(store,origin,{segment,bytes:0},1,head,1)).events[0];
   if(first!==undefined&&first.hlc<=oldest)break;
   try{await readEventSpansV1(store,origin,{segment:segment-1,bytes:0},1,head,1);}catch(error){if((error as {code?:string}).code==="ENOENT")break;throw error;}
  }
  for(const event of (await readEventSpansV1(store,origin,{segment,bytes:0},undefined,head)).events)if(event.operation==="put"&&paths.has(event.path))found.push({origin,path:event.path,hlc:event.hlc,sha256:event.sha256!});
 }
 return found;
}

/** 🏭️ The effects of the checkout `root` on the real log, blockers and agent mesh. */
export function realNotLivePortsV1(root:string,self:string,store:string):NotLivePortsV1{
 const at=(path:string)=>join(root,...path.split("/")),blockers=new Blockers(root,self),mesh=agentMeshPortsV1(root,store,self);
 return {
  tail:()=>readTailV1(at(policy.logPath)),
  live:path=>liveDigestV1(root,path),
  puts:wanted=>laterPutsV1(store,wanted),
  now:Date.now,
  load:()=>{try{const state=JSON.parse(readFileSync(at(policy.statePath),"utf8")) as NotLiveStateV1;if(state.version===1)return state;}catch{}return {version:1,open:{},settled:{}};},
  save:state=>{const file=at(policy.statePath);mkdirSync(dirname(file),{recursive:true});writeFileSync(`${file}.tmp`,JSON.stringify(state));renameSync(`${file}.tmp`,file);},
  report:request=>blockers.report(request).blocker.id,
  resolve:(blocker,resolution)=>{if(blockers.show(blocker,Date.now()).status!=="resolved")blockers.resolve({agent:policy.agent,blocker,resolution});},
  send:async(to,key,en,de)=>(await sendKeyedAgentMessageV1(mesh,{to,key,en,de,session:null})).state,
 };
}

/** 🔂️ One turn on the real effects of the reporting checkout; the line says what changed, nothing when nothing did. */
export async function runNotLiveTurnV1(root:string,send?:NotLivePortsV1["send"]):Promise<string|undefined>{
 const machine=readFleetMachineV1(root);
 if(!notLiveReporterV1(machine)||machine?.storeRoot===undefined)return undefined;
 const ports=realNotLivePortsV1(root,machine.originId,machine.storeRoot),turn=await notLiveTurnV1(send===undefined?ports:{...ports,send});
 return turn.reported+turn.notes+turn.settled+turn.failed===0?undefined:both("turn",turn);
}

/** 🧵️ Runs one turn in a process of its own, because a blocker report replays every log synchronously for seconds. */
const spawnTurn=(root:string,signal:AbortSignal):Promise<string|undefined>=>new Promise((done,failed)=>{
 const child=spawn(process.execPath,[fileURLToPath(import.meta.url),root],{stdio:["ignore","pipe","pipe"],windowsHide:true,signal,timeout:policy.turnTimeoutMilliseconds});
 let line="",error="";
 child.stdout.on("data",chunk=>{line+=chunk;});child.stderr.on("data",chunk=>{error=(error+chunk).slice(-2000);});
 child.on("error",failed);child.on("close",code=>{if(code===0)done(line.trim()||undefined);else failed(new Error(error.trim()||`exit ${code}`));});
});

/** ⏱️ The reporter a sidecar calls on every sweep: at most every `everyMilliseconds`, only on the reporting machine and one turn at a time. */
export function createNotLiveReporterV1(root:string,signal:AbortSignal,now:()=>number=Date.now):()=>Promise<string|undefined>{
 let last=-Infinity,busy=false;
 return async()=>{
  if(busy||now()-last<policy.everyMilliseconds||!notLiveReporterV1(readFleetMachineV1(root)))return undefined;
  last=now();busy=true;
  try{return await spawnTurn(root,signal);}finally{busy=false;}
 };
}

if(import.meta.main){
 const line=await runNotLiveTurnV1(process.argv[2]!);
 if(line!==undefined)process.stdout.write(line+"\n");
}
