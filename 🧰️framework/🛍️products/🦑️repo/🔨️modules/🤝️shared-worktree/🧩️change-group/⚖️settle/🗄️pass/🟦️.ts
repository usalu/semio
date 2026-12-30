/** 🗄️ One pass of the hub over the held saves: judge each, write it down, and in settle mode act: publish live's text again through the authority requests, write a clean merge over exactly the judged text, or put the save aside and tell its author once.
 * A parked save is told to its author at once and live's text is asserted only shortly before the daemon would apply the save, and only while that very hold is there. Nothing is done before both copies of the versions are written.
 * The holds, their ledger and the blobs are only read. What was asked and whom to tell is kept, so a restart goes on where it was.
 * @see ../🟦️.ts
 * @see ../../../🔁️replica/🏛️authority/🟨️.mjs */
import {createHash} from "node:crypto";
import {chmodSync,closeSync,existsSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {writeAuthorityBatchV1,type AuthorityRequestV1} from "../../../🔁️replica/🏛️authority/🟨️.mjs";
import {blobPathV1} from "../../../📒️journal/🟦️.ts";
import type {SourceFactsV1,TreeViewV1} from "../../../🧩️missing-half/🟦️.ts";
import {SETTLE_POLICY_V1,settleAddedV1,settleNeedsV1,settlePlanV1,settleTextV1,settleVerdictV1,type SettleDefinitionsV1,type SettleVerdictV1} from "../🟦️.ts";

/** 🧾️ One decision, enough to check it by hand: the three contents by sha256 and, for a merge, the lines each side adds. */
export type SettleLogV1=Readonly<{version:1;atMs:number;due:string;dueMs:number;origin:string;path:string;planned:string|null;verdict:string;reason:string;base:string|null;live:string|null;save:string;hlc:string;acts:boolean;adds?:Readonly<{live:readonly string[];save:readonly string[]}>}>;
export type SettlePortsV1=Readonly<{root:string;store:string;definitions:SettleDefinitionsV1;facts:SourceFactsV1;take:boolean|(()=>boolean);now:()=>number;log:(row:SettleLogV1)=>void;notify(to:string,key:string,en:string,de:string):Promise<"sent"|"already"|"unreachable">;report(path:string,en:string,de:string):Promise<boolean>;second(clock:string,files:Readonly<Record<string,Uint8Array|string>>):string;beforeWrite?:(path:string)=>void;written?:(path:string)=>void}>;
type NoticeV1={to:string;path:string;reason:string;kept:string;save:string;live:string;due:string;act:string;told:boolean;failedMs?:number;reported?:boolean};
export type SettleStateV1={cursor:number;bases:Map<string,string>;asked:Map<string,number>;reported:Map<string,number>;logged:Set<string>;notices:Map<string,NoticeV1>};

const folder=(root:string,...parts:string[]):string=>join(root,".cache","f","groups","settled",...parts);
const hashOf=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 🧠️ The state of the pass, read back from the checkout. */
export function settleStateV1(root:string):SettleStateV1{
 let kept:{asked?:[string,number][];reported?:[string,number][];notices?:[string,NoticeV1][]}={};
 try{kept=JSON.parse(readFileSync(folder(root,"state.json"),"utf8")) as typeof kept;}catch{}
 return{cursor:-1,bases:new Map(),asked:new Map(kept.asked),reported:new Map(kept.reported),logged:new Set(),notices:new Map(kept.notices)};
}

/** 🎚️ Whether the pass may act, from the switch file of the live tree; anything unreadable means observe. */
export function settleTakesV1(root:string):boolean{
 try{return (JSON.parse(readFileSync(join(root,SETTLE_POLICY_V1.switchPath),"utf8")) as {mode?:string}).mode==="settle";}catch{return false;}
}

/** 📒️ Takes in the rows the ledger of held changes grew by: whole lines from the byte cursor on, at first only its tail. */
function ledgerV1(root:string,state:SettleStateV1):void{
 let descriptor:number;
 try{descriptor=openSync(join(root,".cache","f","held-stale.jsonl"),"r");}catch{return;}
 try{
  const{size}=fstatSync(descriptor);
  if(state.cursor>size)state.cursor=0;
  const first=state.cursor<0;
  if(first)state.cursor=Math.max(0,size-SETTLE_POLICY_V1.ledgerTailBytes);
  let skip=first&&state.cursor>0;
  while(state.cursor<size){
   const buffer=Buffer.alloc(Math.min(size-state.cursor,SETTLE_POLICY_V1.ledgerChunkBytes)),count=readSync(descriptor,buffer,0,buffer.length,state.cursor),end=buffer.subarray(0,count).lastIndexOf(10)+1;
   if(end===0){if(count===SETTLE_POLICY_V1.ledgerChunkBytes)state.cursor+=count;break;}
   for(const line of buffer.toString("utf8",0,end).split("\n")){
    if(skip){skip=false;continue;}
    if(!line.includes('"stale-writer"'))continue;
    try{const row=JSON.parse(line) as {path:string;sha256:string;base?:string};if(typeof row.base==="string")state.bases.set(`${row.path}\0${row.sha256}`,row.base);}catch{}
   }
   state.cursor+=end;
  }
 }finally{closeSync(descriptor);}
}

function holdsV1(root:string):readonly Readonly<{path:string;sha256:string;hlc:string}>[]{
 try{return (JSON.parse(readFileSync(join(root,".cache","f","boot","stale-holds.json"),"utf8")) as {holds:{path:string;sha256:string;hlc:string}[]}).holds.filter(hold=>typeof hold.path==="string"&&/^[0-9a-f]{64}$/u.test(hold.sha256)&&typeof hold.hlc==="string");}catch{return [];}
}

function plainV1(file:string):Buffer|undefined{
 try{return lstatSync(file).isFile()?readFileSync(file):undefined;}catch{return undefined;}
}

type JudgedV1=Readonly<{hold:Readonly<{path:string;sha256:string;hlc:string}>;now:number;clock:number;origin:string;target:string;base:string|undefined;bytes:Readonly<{base:Buffer|undefined;save:Buffer|undefined;live:Buffer|undefined}>;found:SettleVerdictV1;needs:readonly string[]}>;

/** 🌳️ The tree as the others have it: the live files without those the daemon reports as not published, `over` on top. */
function viewV1(root:string,over:ReadonlyMap<string,string>):TreeViewV1{
 let unsent=new Set<string>();
 try{unsent=new Set((JSON.parse(readFileSync(join(root,".cache","f","held-puts.json"),"utf8")) as {paths?:string[]}).paths??[]);}catch{}
 return{text:path=>over.get(path)??(unsent.has(path)?undefined:plainV1(join(root,path))?.toString("utf8"))};
}

/** 🤝️ Judges all held saves at once: a clean merge that would newly need something live does not offer is written only if other clean merges of held saves bring it, those that offer before those that need; else it waits, and is parked shortly before it is due. */
function judgeV1(ports:SettlePortsV1,state:SettleStateV1,holds:readonly Readonly<{path:string;sha256:string;hlc:string}>[],ignoreText:string):readonly JudgedV1[]{
 const{root,store}=ports,rows=holds.map(hold=>{
  const now=ports.now(),clock=Number(hold.hlc.slice(0,13)),origin=hold.hlc.slice(21),target=join(root,hold.path),base=state.bases.get(`${hold.path}\0${hold.sha256}`);
  const bytes={base:base===undefined?undefined:plainV1(blobPathV1(store,base)),save:plainV1(blobPathV1(store,hold.sha256)),live:hold.path.includes("..")?undefined:plainV1(target)};
  return{hold,now,clock,origin,target,base,bytes,found:settleVerdictV1({path:hold.path,...bytes,ageMs:now-clock,ignoreText,tree:viewV1(root,new Map())},ports.definitions),needs:[] as readonly string[]};
 });
 const merged=new Map<string,(typeof rows)[number]>();
 for(const row of rows)if(row.found.verdict==="merge"&&!merged.has(row.hold.path))merged.set(row.hold.path,row);
 const text=(path:string):string=>Buffer.from(merged.get(path)!.found.merged!).toString("utf8"),live=viewV1(root,new Map()),fit=new Set(merged.keys()),lacking=new Map<string,readonly string[]>();
 for(let shrunk=true;shrunk;){
  shrunk=false;
  const after=viewV1(root,new Map([...fit].map(path=>[path,text(path)])));
  for(const path of fit){
   const overlaid:TreeViewV1={text:other=>other===path?live.text(path):after.text(other)},needs=settleNeedsV1(path,text(path),overlaid,ports.facts);
   if(needs.length>0){fit.delete(path);lacking.set(path,needs);shrunk=true;}
  }
 }
 const offers=new Map([...fit].map(path=>[path,settleNeedsV1(path,text(path),live,ports.facts).map(need=>need.split("#")[0]!).filter(other=>fit.has(other))])),order:string[]=[],seen=new Set<string>();
 const visit=(path:string):void=>{if(seen.has(path))return;seen.add(path);for(const other of offers.get(path)!)visit(other);order.push(path);};
 for(const path of [...fit].sort())visit(path);
 const rank=(row:Readonly<{hold:Readonly<{path:string}>}>):number=>fit.has(row.hold.path)?order.indexOf(row.hold.path):order.length;
 return rows.map(row=>{
  const needs=merged.get(row.hold.path)===row?lacking.get(row.hold.path):undefined;
  if(needs===undefined)return{...row,needs:merged.get(row.hold.path)===row?offers.get(row.hold.path)??[]:[]};
  const reason=`needs ${needs.join(", ")}`,late=settlePlanV1("needs-other",row.clock,row.now).now;
  return{...row,needs:[],found:{verdict:late?"park" as const:"needs-other" as const,reason}};
 }).sort((left,right)=>rank(left)-rank(right));
}

/** 🗄️ Writes the three versions of a held save to both places; answers the second one, nothing when a place cannot be written. */
function keepV1(ports:SettlePortsV1,row:Pick<JudgedV1,"hold"|"bytes">):string|undefined{
 const files:Record<string,Uint8Array|string>={path:row.hold.path,...Object.fromEntries(Object.entries(row.bytes).filter((entry):entry is [string,Buffer]=>entry[1]!==undefined))};
 try{
  mkdirSync(folder(ports.root,row.hold.hlc),{recursive:true});
  for(const[name,content]of Object.entries(files))if(!existsSync(folder(ports.root,row.hold.hlc,name)))writeFileSync(folder(ports.root,row.hold.hlc,name),content);
  return ports.second(row.hold.hlc,files);
 }catch{return undefined;}
}

/** 🕸️ The merges that belong together with `path`: those it needs and those that need it, in the order they are written. */
function groupV1(judged:readonly JudgedV1[],path:string):readonly JudgedV1[]{
 const merges=judged.filter(row=>row.found.verdict==="merge"),group=new Set([path]);
 for(let grown=true;grown;){
  grown=false;
  for(const row of merges)for(const other of row.needs)if(group.has(row.hold.path)!==group.has(other)){group.add(row.hold.path);group.add(other);grown=true;}
 }
 return merges.filter((row,at)=>group.has(row.hold.path)&&merges.findIndex(first=>first.hold.path===row.hold.path)===at);
}

/** ✍️ Writes merges over exactly the judged texts, all of them or none: every text is prepared, then checked, then moved into place. */
function writeGroupV1(ports:SettlePortsV1,group:readonly JudgedV1[]):void{
 const temporaries=group.map(row=>{
  const temporary=`${row.target}.settle-${process.pid}.tmp`;
  writeFileSync(temporary,row.found.merged!);
  if(process.platform!=="win32")chmodSync(temporary,lstatSync(row.target).mode&0o777);
  ports.beforeWrite?.(row.hold.path);
  return temporary;
 });
 const holds=holdsV1(ports.root),unchanged=group.every(row=>{const still=plainV1(row.target);return still!==undefined&&row.bytes.live!==undefined&&hashOf(still)===hashOf(row.bytes.live)&&holds.some(other=>other.hlc===row.hold.hlc&&other.sha256===row.hold.sha256&&other.path===row.hold.path);});
 group.forEach((row,at)=>{if(unchanged){renameSync(temporaries[at]!,row.target);ports.written?.(row.hold.path);}else rmSync(temporaries[at]!,{force:true});});
}

/** 🔂️ One pass. */
export async function settleTurnV1(ports:SettlePortsV1,state:SettleStateV1,signal?:AbortSignal):Promise<void>{
 const{root,store}=ports,holds=[...holdsV1(root)].sort((left,right)=>left.hlc<right.hlc?-1:1);
 const save=():void=>{mkdirSync(folder(root),{recursive:true});writeFileSync(folder(root,"state.tmp"),JSON.stringify({asked:[...state.asked],reported:[...state.reported],notices:[...state.notices]}));renameSync(folder(root,"state.tmp"),folder(root,"state.json"));};
 if(holds.length>0)ledgerV1(root,state);
 const ignoreText=plainV1(join(root,".gitignore"))?.toString("utf8")??"";
 const judged=judgeV1(ports,state,holds,ignoreText),together=new Set<string>();
 for(const{hold,now,clock,origin,target,base,bytes,found,needs}of judged){
  signal?.throwIfAborted();
  const acts=typeof ports.take==="function"?ports.take():ports.take;
  const liveSha=bytes.live===undefined?"":hashOf(bytes.live),mark=`${hold.path}\0${hold.sha256}\0${hold.hlc}\0${found.verdict}\0${found.reason}`;
  const dueMs=clock+SETTLE_POLICY_V1.dueMilliseconds,due=new Date(dueMs).toISOString(),plan=found.verdict==="skip"||found.verdict==="reserved"?undefined:settlePlanV1(found.verdict,clock,now),planned=plan===undefined?null:new Date(plan.atMs).toISOString();
  if(!state.logged.has(mark)){state.logged.add(mark);const adds=found.verdict==="merge"?{adds:{live:settleAddedV1(bytes.base!,bytes.live!),save:settleAddedV1(bytes.base!,bytes.save!)}}:{};ports.log({version:1,atMs:now,due,dueMs,origin,path:hold.path,planned,verdict:found.verdict,reason:found.reason,base:base??null,live:liveSha||null,save:hold.sha256,hlc:hold.hlc,acts,...adds});}
  const id=`${hold.path}\0${hold.sha256}\0${hold.hlc}`,kept=`.cache/f/groups/settled/${hold.hlc}`;
  let second="";
  const keep=():boolean=>{const kept=keepV1(ports,{hold,bytes});second=kept??"";return kept!==undefined;};
  const reportOnce=async(key:string,text:Readonly<{en:string;de:string}>):Promise<void>=>{
   if(state.reported.has(key))return;
   if(await ports.report(hold.path,text.en,text.de)){state.reported.set(key,now);save();}
  };
  if(found.verdict==="reserved"){
   keep();
   const late=now>=dueMs-SETTLE_POLICY_V1.lastReportMilliseconds,text=settleTextV1("reserved",{path:hold.path,origin,due,kept});
   await reportOnce(id,text);
   if(late&&state.reported.get(id)!==now)await reportOnce(`${id}\0last`,text);
   continue;
  }
  if(!acts||found.verdict==="wait"||found.verdict==="skip"||plan===undefined)continue;
  if(found.verdict!=="park"&&!plan.now)continue;
  if(!keep()){await reportOnce(`${id}\0second`,settleTextV1("notKept",{path:hold.path,origin,due}));continue;}
  const held=():boolean=>holdsV1(root).some(other=>other.hlc===hold.hlc&&other.sha256===hold.sha256&&other.path===hold.path);
  if(found.verdict==="merge"){
   if(together.has(hold.path))continue;
   const group=groupV1(judged,hold.path);
   for(const row of group)together.add(row.hold.path);
   if(group.every(row=>keepV1(ports,row)!==undefined))writeGroupV1(ports,group);
   else await reportOnce(`${id}\0second`,settleTextV1("notKept",{path:hold.path,origin,due}));
   continue;
  }
  if(found.verdict==="park"){
   const key=`settle-${hashOf(Buffer.from(`${hold.path}\0${hold.sha256}`)).slice(0,24)}`;
   if(!state.notices.has(key)){state.notices.set(key,{to:origin,path:hold.path,reason:found.reason,kept:`${kept} + ${second}`,save:hold.sha256,live:liveSha||"-",due,act:planned!,told:false});save();}
  }
  const asked=`${id}\0${liveSha}`;
  if(plan.now&&liveSha!==""&&held()&&now-(state.asked.get(asked)??-Infinity)>=SETTLE_POLICY_V1.retryMilliseconds){
   const request:AuthorityRequestV1={version:1,path:hold.path,sha256:liveSha,base:hold.sha256,hlc:hold.hlc,origin,atMs:now};
   writeAuthorityBatchV1(root,[request]);
   state.asked.set(asked,now);save();
  }
 }
 for(const[key,notice]of state.notices){
  if(notice.told)continue;
  signal?.throwIfAborted();
  const text=settleTextV1("parked",{path:notice.path,reason:notice.reason,kept:notice.kept,save:notice.save,live:notice.live,due:notice.due,act:notice.act}),now=ports.now();
  let state_:"sent"|"already"|"unreachable"="unreachable";
  try{state_=await ports.notify(notice.to,key,text.en,text.de);}catch{}
  if(state_!=="unreachable"){notice.told=true;save();continue;}
  if(notice.failedMs===undefined){notice.failedMs=now;save();}
  if(!notice.reported&&now-notice.failedMs>=SETTLE_POLICY_V1.unreachableReportMilliseconds){
   const report=settleTextV1("untold",{path:notice.path,origin:notice.to,due:notice.due,kept:notice.kept});
   if(await ports.report(notice.path,report.en,report.de)){notice.reported=true;save();}
  }
 }
 for(const rows of[state.asked,state.reported])for(const[key,at]of rows)if(ports.now()-at>SETTLE_POLICY_V1.forgetMilliseconds)rows.delete(key);
}
