/** 🗄️ The hub part of the courier: one verdict per announced row, then the write of what may be created. It only ever creates: a name that exists stays as it is. In observing mode the same rows are judged and logged and nothing is written.
 * A path goes to git in one bounded question and to every other machine in one question each; without complete answers nothing is created.
 * @see ../🟦️.ts */
import {courierModeV1} from "../🎚️switch/🟦️.ts";
import {createHash} from "node:crypto";
import {linkSync,lstatSync,mkdirSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {type SourceFactsV1} from "../../../🧩️missing-half/🟦️.ts";
import {courierExpandV1,courierGroupsV1,type CourierExpansionV1,type CourierGroupV1} from "../🕸️group/🟦️.ts";
import {storePathsV1} from "../../../📒️journal/🟦️.ts";
import {COURIER_POLICY_V1,courierBlockedV1,courierLimitV1,courierManifestV1,courierProposalV1,courierRefusalV1,courierTextV1,courierVerdictV1,type AnnouncementV1,type CourierElsewhereV1,type CourierExcuseV1,type CourierJournalV1,type CourierSayV1,type CourierSwitchV1,type CourierVerdictV1,type CourierVersionV1} from "../🟦️.ts";

export type CourierWantedV1=Readonly<{origin:string;path:string;sha256:string;bytes:number}>;
/** 🕸️ The answer of one other machine: per asked path the sha256 it holds, `null` where it has no file, no entry where it cannot say; `files` absent means it could not be asked. */
export type CourierPeerV1=Readonly<{machine:string;files:ReadonlyMap<string,string|null>|undefined;contents?:ReadonlyMap<string,Uint8Array>;refuses?:ReadonlySet<string>}>;
export type CourierJudgedV1=Readonly<{machine:string;path:string;sha256:string;verdict:CourierVerdictV1|"grouped"|"half"|"ask-author"|"created";reason:string;namedBy?:readonly string[];elsewhere?:readonly CourierElsewhereV1[];proposal?:CourierVersionV1}>;
export type CourierHubV1=Readonly<{
 root:string;store:string;origin:string;journal:CourierJournalV1;facts:SourceFactsV1;
 committed(files:readonly Readonly<{path:string;bytes:Uint8Array}>[],signal?:AbortSignal):Promise<ReadonlySet<string>|undefined>;
 mesh?:(paths:readonly string[],signal?:AbortSignal,skip?:(machine:string,path:string)=>boolean)=>Promise<readonly CourierPeerV1[]>;
 names?:(paths:readonly string[],signal?:AbortSignal)=>Promise<ReadonlyMap<string,readonly string[]>>;
 rows?:readonly CourierWantedV1[];standing?:(machines:readonly string[],nowMs:number)=>Promise<ReadonlyMap<string,CourierExcuseV1>>;publish?:(rows:readonly Readonly<{origin:string;path:string;sha256:string;verdict:string}>[])=>Promise<void>;take:boolean|(()=>boolean);say:CourierSayV1;log:(row:CourierJudgedV1)=>void;written?:(path:string)=>void;worker?:(origin:string,paths:readonly string[])=>Promise<ReadonlyMap<string,Uint8Array|null>>;keeps?:boolean;record?:(group:Readonly<{origin:string}>&CourierGroupV1)=>void;notify?:(origin:string,key:string,en:string,de:string)=>Promise<unknown>;
}>;
type CourierAnswerV1=Readonly<{atMs:number;found:string|null;bytes?:Uint8Array}>;
export type CourierHubStateV1={files:Map<string,Readonly<{atMs:number;bytes:Uint8Array|null}>>;logged:Set<string>;answers:Map<string,CourierAnswerV1>;silent:Map<string,number>;said:Map<string,number>};
export const courierHubStateV1=():CourierHubStateV1=>({files:new Map(),logged:new Set(),answers:new Map(),silent:new Map(),said:new Map()});

/** 📎️ What the changed, not yet sent files of a machine refer to, as it announced it. */
function announcedReferencesV1(store:string,origin:string):ReadonlySet<string>{
 try{return new Set((JSON.parse(readFileSync(join(storePathsV1(store).origins,origin,COURIER_POLICY_V1.announcementName),"utf8")) as AnnouncementV1).refersTo??[]);}catch{return new Set();}
}

/** 🏘️ The file names of each folder beside `folder` on live. */
function siblingsV1(root:string,folder:string):readonly ReadonlySet<string>[]{
 const above=folder.slice(0,folder.lastIndexOf("/"));
 try{return readdirSync(join(root,above),{withFileTypes:true}).filter(entry=>entry.isDirectory()&&`${above}/${entry.name}`!==folder).slice(0,COURIER_POLICY_V1.maximumSiblings).map(entry=>new Set(readdirSync(join(root,above,entry.name))));}catch{return [];}
}

/** 🎚️ The switch of the live tree with its mode and its limits of one group. */
export function courierSwitchV1(root:string):CourierSwitchV1{
 let set:Partial<CourierSwitchV1>={};
 try{set=JSON.parse(readFileSync(join(root,COURIER_POLICY_V1.switchPath),"utf8")) as Partial<CourierSwitchV1>;}catch{}
 return{mode:courierModeV1(root),maximumGroupFiles:set.maximumGroupFiles??COURIER_POLICY_V1.maximumGroupFiles,maximumGroupBytes:set.maximumGroupBytes??COURIER_POLICY_V1.maximumGroupBytes};
}

/** 🎚️ Whether the hub may create files, from the switch file of the live tree; anything unreadable means observe. */
export function courierTakesV1(root:string):boolean{
 try{return (JSON.parse(readFileSync(join(root,COURIER_POLICY_V1.switchPath),"utf8")) as {mode?:string}).mode==="take";}catch{return false;}
}

const hashOf=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const gone=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??"");

/** 🪞️ The sha256 of a live file, `null` when nothing is there, `""` when something else than a plain file below plain folders is in the way. */
function liveV1(root:string,path:string):string|null{
 const parts=path.split("/");
 let at=root;
 for(const[index,part]of parts.entries()){
  at=join(at,part);
  let info;
  try{info=lstatSync(at);}catch(error){if(gone(error))return null;throw error;}
  if(index<parts.length-1?!info.isDirectory():!info.isFile())return "";
 }
 return hashOf(readFileSync(at));
}

function announcedV1(store:string,nowMs:number,age:number|undefined):readonly (CourierWantedV1&Readonly<{ageMs:number}>)[]{
 const{origins}=storePathsV1(store);
 let names:string[];
 try{names=readdirSync(origins).sort();}catch{return [];}
 return names.filter(name=>/^[a-z0-9][a-z0-9-]{0,39}$/u.test(name)).flatMap(origin=>{
  try{
   const file=join(origins,origin,COURIER_POLICY_V1.announcementName),info=statSync(file);
   if(info.size>2*COURIER_POLICY_V1.maximumAnnouncementBytes)return [];
   const found=JSON.parse(readFileSync(file,"utf8")) as AnnouncementV1,ageMs=age??Math.max(0,nowMs-info.mtimeMs);
   return found.rows.slice(0,COURIER_POLICY_V1.maximumRows).filter(row=>typeof row.path==="string"&&/^[0-9a-f]{64}$/u.test(row.sha256)).map(row=>({origin,path:row.path,sha256:row.sha256,bytes:row.bytes,ageMs}));
  }catch{return [];}
 });
}

/** ✍️ Creates one file: a temporary file beside it, then a link, which fails when the name exists. */
function createV1(root:string,path:string,bytes:Uint8Array):boolean{
 const target=join(root,path),temporary=join(dirname(target),`.courier-${process.pid}.tmp`);
 mkdirSync(dirname(target),{recursive:true});writeFileSync(temporary,bytes);
 try{linkSync(temporary,target);return true;}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return false;throw error;}finally{rmSync(temporary,{force:true});}
}

/** 🔂️ One turn over the announced rows, or over the given `rows`; returns every judged row. `ageMs` overrides the age of the announcements. */
export async function courierHubTurnV1(hub:CourierHubV1,state:CourierHubStateV1,nowMs:number,ageMs?:number,signal?:AbortSignal):Promise<readonly CourierJudgedV1[]>{
 const{root,journal}=hub,listed=hub.rows?.map(row=>({...row,ageMs:0}))??announcedV1(hub.store,nowMs,ageMs),limits=courierSwitchV1(root),expansions=new Map<string,CourierExpansionV1>(),fetched=new Map<string,Uint8Array>();
 const liveText=(path:string):string|undefined=>{try{return lstatSync(join(root,path)).isFile()?readFileSync(join(root,path),"utf8"):undefined;}catch{return undefined;}};
 const rows=[...listed],kept=(sha256:string):string=>join(root,".cache","f","courier","fetched",sha256);
 for(const[key,held]of state.files)if(nowMs-held.atMs>=COURIER_POLICY_V1.answerMilliseconds)state.files.delete(key);
 const ask=async(origin:string,paths:readonly string[]):Promise<ReadonlyMap<string,Uint8Array|null>>=>{
  const unknown=paths.filter(path=>!state.files.has(`${origin}\0${path}`));
  if(unknown.length>0&&hub.worker!==undefined)for(const[path,bytes]of await hub.worker(origin,unknown))state.files.set(`${origin}\0${path}`,{atMs:nowMs,bytes});
  return new Map(paths.flatMap(path=>{const held=state.files.get(`${origin}\0${path}`);return held===undefined?[]:[[path,held.bytes] as const];}));
 };
 const worth=(row:CourierWantedV1):boolean=>courierRefusalV1(row.path,undefined,ignoreNow,row.bytes)===undefined&&liveV1(root,row.path)===null&&journal.history(row.path).length===0;
 let ignoreNow="";try{ignoreNow=readFileSync(join(root,".gitignore"),"utf8");}catch{}
 await journal.refresh(signal);
 for(const origin of [...new Set(listed.map(row=>row.origin))]){
  const own=new Map<string,Uint8Array>(),wanted=listed.filter(found=>found.origin===origin&&worth(found));
  const missing:CourierWantedV1[]=[];
  for(const row of wanted){
   let bytes:Uint8Array|undefined;
   try{bytes=readFileSync(kept(row.sha256));}catch{}
   if(bytes!==undefined&&hashOf(bytes)===row.sha256){own.set(row.path,bytes);fetched.set(row.sha256,bytes);}else missing.push(row);
  }
  const answers=missing.length===0?new Map<string,Uint8Array|null>():await ask(origin,missing.map(row=>row.path));
  for(const row of missing){
   const bytes=answers.get(row.path);
   if(!bytes||bytes.length!==row.bytes||hashOf(bytes)!==row.sha256){if(bytes)state.files.delete(`${origin}\0${row.path}`);continue;}
   own.set(row.path,bytes);fetched.set(row.sha256,bytes);
   if(hub.keeps!==false){mkdirSync(dirname(kept(row.sha256)),{recursive:true});writeFileSync(kept(row.sha256),bytes);}
  }
  for(const row of listed)if(row.origin===origin&&!own.has(row.path))own.set(row.path,new Uint8Array(0));
  const expansion=await courierExpandV1(own,{facts:hub.facts,live:path=>own.has(path)?undefined:liveText(path),fetch:paths=>ask(origin,paths)},{files:Math.max(limits.maximumGroupFiles,own.size),bytes:limits.maximumGroupBytes+[...own.values()].reduce((sum,bytes)=>sum+bytes.length,0)});
  expansions.set(origin,expansion);
  for(const[path,bytes]of expansion.added){const sha256=hashOf(bytes);fetched.set(sha256,bytes);rows.push({origin,path,sha256,bytes:bytes.length,ageMs:0});}
 }
 if(rows.length===0){await hub.publish?.([]);return [];}
 const{complete}=await journal.refresh(signal);
 let ignore="";try{ignore=readFileSync(join(root,".gitignore"),"utf8");}catch{}
 const early=rows.map(row=>{
  const refused=courierRefusalV1(row.path,undefined,ignore,row.bytes),live=refused===undefined?liveV1(root,row.path):null,history=journal.history(row.path);
  return{...row,refused,live,history,rival:rows.some(other=>other.path===row.path&&other.sha256!==row.sha256)};
 });
 const open=early.filter(row=>row.refused===undefined&&row.live===null&&row.history.length===0);
 const paths=[...new Set(open.map(row=>row.path))].sort(),answered=(machine:string,row:CourierWantedV1):CourierAnswerV1|undefined=>{const held=state.answers.get(`${machine}\0${row.path}\0${row.sha256}`);return held!==undefined&&nowMs-held.atMs<COURIER_POLICY_V1.answerMilliseconds?held:undefined;};
 const own=(machine:string,row:CourierWantedV1):boolean=>hub.rows===undefined&&row.origin===machine;
 const peers=paths.length===0||hub.mesh===undefined?[]:await hub.mesh(paths,signal,(machine,path)=>open.every(row=>row.path!==path||own(machine,row)||answered(machine,row)!==undefined));
 for(const[key,held]of state.answers)if(nowMs-held.atMs>=COURIER_POLICY_V1.answerMilliseconds)state.answers.delete(key);
 for(const peer of peers)for(const row of open){const found=peer.files?.get(row.path);if(found!==undefined)state.answers.set(`${peer.machine}\0${row.path}\0${row.sha256}`,{atMs:nowMs,found,bytes:peer.contents?.get(row.path)});}
 const contents=new Map<string,Uint8Array>(),broken=new Set<string>(),key=(row:CourierWantedV1):string=>`${row.origin}\0${row.path}`;
 for(const row of open){
  let bytes:Uint8Array|undefined;
  bytes=fetched.get(row.sha256)??(hub.rows===undefined?undefined:answered(row.origin,row)?.bytes);
  if(bytes===undefined)continue;
  if(bytes.length!==row.bytes||hashOf(bytes)!==row.sha256)broken.add(key(row));else contents.set(key(row),bytes);
 }
 const asked=open.flatMap(row=>contents.has(key(row))?[{path:row.path,bytes:contents.get(key(row))!}]:[]),committed=asked.length===0?new Set<string>():await hub.committed(asked,signal);
 const names=hub.names===undefined||paths.length===0?undefined:await hub.names(paths,signal);
 const others=(row:CourierWantedV1):readonly CourierPeerV1[]=>peers.filter(peer=>peer.machine!==hub.origin&&peer.machine!==row.origin);
 const silent=[...new Set(open.flatMap(row=>others(row).filter(peer=>answered(peer.machine,row)===undefined).map(peer=>peer.machine)))],excused=silent.length===0||hub.standing===undefined?new Map<string,CourierExcuseV1>():await hub.standing(silent,nowMs);
 const coming=new Set(open.map(row=>row.path)),here=(path:string):boolean=>coming.has(path)||liveV1(root,path)!==null;
 const judged=early.map(row=>{
  const bytes=contents.get(key(row));
  const elsewhere=(open.includes(row)?others(row):[]).map((peer):CourierElsewhereV1=>{
   const found=answered(peer.machine,row)?.found;
   if(found!==undefined)return found===null?{machine:peer.machine,state:"absent"}:{machine:peer.machine,state:found===row.sha256?"same":"other",sha256:found};
   return excused.has(peer.machine)?{machine:peer.machine,state:"excused",why:excused.get(peer.machine)}:{machine:peer.machine,state:peer.files===undefined?"unreachable":"unknown",...peer.refuses?.has(row.path)?{why:"refuses-the-file" as const}:{}};
  });
  const refused=row.refused??(broken.has(key(row))?"not-shared" as const:bytes===undefined?undefined:courierRefusalV1(row.path,bytes,ignore));
  const judgement=courierVerdictV1({sha256:row.sha256,live:row.live,history:row.history,rival:row.rival,ageMs:row.ageMs,complete,elsewhere,refused,committed:!open.includes(row)?false:bytes===undefined?undefined:committed?.has(row.path)});
  const manifest=judgement==="take"&&row.path.endsWith("Cargo.toml")?courierManifestV1(row.path,Buffer.from(bytes!).toString("utf8"),here):undefined,verdict=manifest===undefined?judgement:"wait";
  const publishers=(names?.get(row.path)??[]).flatMap(importer=>{const head=journal.history(importer).at(-1);return head===undefined?[]:[head.origin];});
  const proposal=verdict!=="rival"?undefined:courierProposalV1([...rows.filter(other=>other.path===row.path).map(other=>({machine:other.origin,sha256:other.sha256})),...elsewhere.flatMap(other=>other.sha256===undefined?[]:[{machine:other.machine,sha256:other.sha256}])],publishers);
  const named=(wanted:CourierElsewhereV1["state"]):string=>elsewhere.filter(other=>other.state===wanted).map(other=>other.machine).join(",");
  const reason=verdict==="refused"?broken.has(key(row))?"blob-differs":refused!:verdict==="rival"?`other version on ${named("other")||"an announcing machine"}; announced by ${row.origin}`:verdict==="unreachable"?`not asked: ${named("unreachable")}`:manifest!==undefined?manifest:verdict==="wait"?!complete?"journals incomplete":bytes===undefined?"bytes not here":committed===undefined?"no complete answer of git":elsewhere.some(other=>other.why==="refuses-the-file")?`${elsewhere.filter(other=>other.why==="refuses-the-file").map(other=>other.machine).join(",")} refuses the file`:`no readable answer of ${named("unknown")}`:verdict==="replayed"?"deleted before or committed before":verdict==="take"?["new",...elsewhere.filter(other=>other.state==="excused").map(other=>`not asked: ${other.machine} (${other.why})`)].join("; "):verdict;
  return{row,bytes,out:{machine:row.origin,path:row.path,sha256:row.sha256,verdict:verdict as CourierJudgedV1["verdict"],reason,namedBy:names?.get(row.path),elsewhere,proposal}};
 });
 const groups:(typeof judged[number]&{origin:string;path:string;sha256:string;bytes:Uint8Array})[][]=[],records:(CourierGroupV1&{origin:string})[]=[];
 const everyPath=[...new Set(judged.map(found=>found.row.path))],referrers=hub.names===undefined?undefined:await hub.names(everyPath,signal);
 for(const[origin,expansion]of expansions){
  const own=judged.filter(found=>found.row.origin===origin),by=new Map(own.map(found=>[found.row.path,found])),waiting=announcedReferencesV1(hub.store,origin);
  const same=(found:typeof judged[number]):boolean=>found.out.verdict==="known"&&found.row.live===found.row.sha256;
  for(const group of courierGroupsV1(own.map(found=>found.row.path),expansion,{
   blocked:path=>{const found=by.get(path)!;return found.out.verdict==="take"||same(found)?undefined:found.out.verdict;},
   referred:(path,members)=>referrers===undefined||waiting.has(path)||(referrers.get(path)??[]).some(importer=>!members.has(importer)),
   siblings:folder=>siblingsV1(root,folder)
  })){
   records.push({...group,origin});
   const members=group.files.map(path=>by.get(path)!);
   if(group.verdict!=="take"){
    const verdict=group.verdict==="blocked"?"grouped" as const:group.verdict;
    for(const found of members)if(found.out.verdict==="take")found.out={...found.out,verdict,reason:group.verdict==="blocked"?`waits for ${group.reason}`:group.reason};
    continue;
   }
   groups.push(members.filter(found=>found.out.verdict==="take").map(found=>({...found,origin,path:found.row.path,sha256:found.row.sha256,bytes:found.bytes!})));
  }
 }
 for(const group of records){
  const mark=`group\0${group.origin}\0${group.verdict}\0${group.files.join("\0")}`;
  if(state.logged.has(mark))continue;
  state.logged.add(mark);hub.record?.(group);
  if(group.verdict==="ask-author"&&(typeof hub.take==="function"?hub.take():hub.take)){const text=courierTextV1("askAuthor",{count:group.files.length,first:group.files[0]!});await hub.notify?.(group.origin,`courier-${hashOf(Buffer.from(mark)).slice(0,24)}`,text.en,text.de);}
 }
 const say=(row:CourierJudgedV1):void=>{const mark=`${row.machine}\0${row.path}\0${row.sha256}\0${row.verdict}`;if(!state.logged.has(mark)){state.logged.add(mark);hub.log(row);}};
 for(const found of judged)say(found.out);
 const unanswered=new Map<string,string[]>();
 for(const found of judged)for(const other of found.out.elsewhere??[])if(other.state==="unreachable"||other.state==="unknown")(unanswered.get(other.machine)??unanswered.set(other.machine,[]).get(other.machine)!).push(`${found.row.path}\0${found.row.sha256}`);
 for(const{machine,count}of courierBlockedV1(state.silent,state.said,unanswered,nowMs))hub.say(courierTextV1("blocked",{machine,count}));
 await hub.publish?.(judged.flatMap(found=>["take","known","grouped"].includes(found.out.verdict)?[]:[{origin:found.out.machine,path:found.out.path,sha256:found.out.sha256,verdict:found.out.verdict}]));
 const takes=():boolean=>typeof hub.take==="function"?hub.take():hub.take;
 const created:CourierJudgedV1[]=[];
 for(const group of courierLimitV1(groups)){
  signal?.throwIfAborted();
  if(!takes())break;
  if(group.some(found=>liveV1(root,found.path)!==null))continue;
  for(const found of group){
   if(!takes()||!createV1(root,found.path,found.bytes))break;
   const row:CourierJudgedV1={...found.out,verdict:"created",reason:`announced by ${found.origin}`};
   say(row);created.push(row);hub.written?.(found.path);rmSync(kept(found.sha256),{force:true});
   hub.say(courierTextV1("created",{path:found.path,origin:found.origin}));
  }
 }
 return [...judged.map(found=>found.out),...created];
}
