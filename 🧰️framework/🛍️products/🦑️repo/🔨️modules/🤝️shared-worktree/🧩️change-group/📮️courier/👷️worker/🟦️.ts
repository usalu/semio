/** 👷️ The worker part of the courier: it announces own new files that the normal way did not publish, and from the announcement until the publication has settled it keeps the author's newest bytes, because an arriving version replaces them.
 * It never writes a content into the store: the installed sync counts a text as published once a blob with its checksum lies there, and may then replace it. The hub reads what it needs from this machine.
 * Bytes are saved before the state names them and the state is saved before anything is done with it, so a crash at any step is finished by the next turn.
 * @see ../🟦️.ts */
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {referencesV1,type SourceFactsV1} from "../../../🧩️missing-half/🟦️.ts";
import {openConflictsV1} from "../../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {replaceOriginFileV1} from "../../../📒️journal/🟦️.ts";
import {COURIER_POLICY_V1,courierArrivalV1,courierRefusalV1,courierTextV1,type CourierJournalV1,type CourierRowV1,type CourierSayV1} from "../🟦️.ts";

export type CourierWorkerV1=Readonly<{root:string;store:string;origin:string;journal:CourierJournalV1;untracked(paths:readonly string[]):Promise<readonly string[]>;say:CourierSayV1;facts?:SourceFactsV1;takes?:()=>boolean;beforeRestore?:(path:string)=>void}>;
export type CourierEntryV1={announced:string[];latest:string|null;announcedMs:number;settledSinceMs?:number;reported?:boolean};
export type CourierStateV1={entries:Map<string,CourierEntryV1>;candidates:Set<string>;changed:Set<string>;written:string;writtenMs:number};

const folder=(root:string,...parts:string[]):string=>join(root,".cache","f","courier",...parts);
const hashOf=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 🧠️ The state of one worker, read back from its checkout when a root is given. */
export function courierStateV1(root?:string):CourierStateV1{
 let entries:[string,CourierEntryV1][]=[];
 if(root!==undefined&&existsSync(folder(root,"worker.json")))entries=Object.entries((JSON.parse(readFileSync(folder(root,"worker.json"),"utf8")) as {entries:Record<string,CourierEntryV1>}).entries);
 return{entries:new Map(entries),candidates:new Set(),changed:new Set(),written:"",writtenMs:0};
}

function atomicV1(file:string,data:string|Uint8Array):void{
 mkdirSync(dirname(file),{recursive:true});writeFileSync(`${file}.${process.pid}.tmp`,data);renameSync(`${file}.${process.pid}.tmp`,file);
}

function fileV1(root:string,path:string):Readonly<{bytes:Buffer;sha256:string;modifiedMs:number}>|"large"|null{
 try{
  const info=lstatSync(join(root,path));
  if(!info.isFile())return null;
  if(info.size>COURIER_POLICY_V1.maximumFileBytes)return "large";
  const bytes=readFileSync(join(root,path));
  return{bytes,sha256:hashOf(bytes),modifiedMs:Math.round(info.mtimeMs)};
 }catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return null;throw error;}
}

/** 🔂️ One turn: the announced paths first, then the candidates, then the announcement. */
export async function courierWorkerTurnV1(worker:CourierWorkerV1,state:CourierStateV1,changed:readonly string[],nowMs:number,signal?:AbortSignal):Promise<void>{
 const{root,origin,journal}=worker,quiet=COURIER_POLICY_V1.quietMilliseconds;
 for(const path of changed)if(!state.entries.has(path))state.candidates.add(path);
 for(const path of changed)state.changed.add(path);
 const{complete}=await journal.refresh(signal);
 const held=openConflictsV1(root),isHeld=(path:string):boolean=>held.get(path)?.held===true;
 const save=():void=>atomicV1(folder(root,"worker.json"),JSON.stringify({version:1,entries:Object.fromEntries(state.entries)}));
 const keep=(bytes:Uint8Array,sha256:string):void=>{if(!existsSync(folder(root,"keep",sha256)))atomicV1(folder(root,"keep",sha256),bytes);};
 const drop=(path:string,entry:CourierEntryV1,kept:boolean):void=>{
  state.entries.delete(path);save();
  if(!kept)for(const sha256 of [...entry.announced,entry.latest])if(sha256!==null&&![...state.entries.values()].some(other=>other.latest===sha256||other.announced.includes(sha256)))rmSync(folder(root,"keep",sha256),{force:true});
 };
 for(const[path,entry]of[...state.entries]){
  signal?.throwIfAborted();
  const file=fileV1(root,path);
  if(file==="large")continue;
  const live=file?.sha256??null,head=journal.history(path).at(-1);
  const arrived=head!==undefined&&head.sha256!==null&&head.origin!==origin&&entry.announced.includes(head.sha256)&&live===head.sha256&&entry.latest===live;
  if(arrived&&entry.settledSinceMs===undefined){entry.settledSinceMs=nowMs;save();}
  else if(!arrived&&entry.settledSinceMs!==undefined){delete entry.settledSinceMs;save();}
  const action=courierArrivalV1({origin,live,announced:entry.announced,latest:entry.latest,head,settledMs:arrived?nowMs-entry.settledSinceMs!:0});
  if(action==="keep"){if(file!==null)keep(file.bytes,file.sha256);entry.latest=live;save();}
  else if(action==="restore"&&worker.takes?.()!==true){
   if(!entry.reported){entry.reported=true;save();worker.say(courierTextV1("wouldRestore",{path,kept:`.cache/f/courier/keep/${entry.latest}`}));}
  }else if(action==="restore"){
   const target=join(root,path),temporary=`${target}.courier-${process.pid}.tmp`;
   writeFileSync(temporary,readFileSync(folder(root,"keep",entry.latest!)));
   worker.beforeRestore?.(path);
   const now=fileV1(root,path);
   if(now!==null&&now!=="large"&&now.sha256===head!.sha256){renameSync(temporary,target);worker.say(courierTextV1("restored",{path}));}
   else rmSync(temporary,{force:true});
  }else if(action==="settled")drop(path,entry,false);
  else if(action==="report"){
   worker.say(courierTextV1(entry.latest===null?"deletedMeanwhile":"otherArrived",{path,origin:head!.origin,kept:`.cache/f/courier/keep/${entry.latest??entry.announced.at(-1)}`}));
   drop(path,entry,true);
  }else if(head===undefined&&live===null&&entry.latest===null&&nowMs-entry.announcedMs>=COURIER_POLICY_V1.forgetMilliseconds)drop(path,entry,false);
 }
 let leftOut=0;
 const ignore=((file:ReturnType<typeof fileV1>)=>file===null||file==="large"?"":file.bytes.toString("utf8"))(fileV1(root,".gitignore"));
 const waiting=[...state.candidates].filter(path=>!state.entries.has(path));
 const untracked=new Set(waiting.length===0?[]:await worker.untracked(waiting));
 for(const path of [...state.candidates]){
  signal?.throwIfAborted();
  const file=state.entries.has(path)||!untracked.has(path)||journal.history(path).length>0?null:fileV1(root,path);
  if(file===null){state.candidates.delete(path);continue;}
  const refused=courierRefusalV1(path,file==="large"?undefined:file.bytes,ignore,file==="large"?COURIER_POLICY_V1.maximumFileBytes+1:file.bytes.length);
  if(refused==="too-large")leftOut++;
  else if(refused!==undefined)state.candidates.delete(path);
  if(refused!==undefined||file==="large"||!complete||isHeld(path)||nowMs-file.modifiedMs<quiet)continue;
  keep(file.bytes,file.sha256);
  state.entries.set(path,{announced:[file.sha256],latest:file.sha256,announcedMs:nowMs});save();state.candidates.delete(path);
 }
 const rows:CourierRowV1[]=[];
 for(const[path,entry]of state.entries){
  const file=fileV1(root,path);
  if(file===null||file==="large"||file.sha256!==entry.latest||journal.history(path).length>0||isHeld(path)||courierRefusalV1(path,file.bytes,ignore)!==undefined)continue;
  if(file.sha256!==entry.announced.at(-1)){
   if(nowMs-file.modifiedMs<quiet)continue;
   entry.announced.push(file.sha256);save();
  }
  rows.push({path,sha256:file.sha256,bytes:file.bytes.length,modifiedMs:file.modifiedMs,announcedMs:entry.announcedMs});
 }
 rows.sort((left,right)=>left.announcedMs-right.announcedMs||(left.path<right.path?-1:1));
 const refersTo=new Set<string>(),live=(path:string):string|undefined=>{const file=fileV1(root,path);return file===null||file==="large"?undefined:file.bytes.toString("utf8");};
 for(const path of state.changed){
  const head=journal.history(path).at(-1),file=head===undefined?null:fileV1(root,path);
  if(file===null||file==="large"||file.sha256===head!.sha256||worker.facts===undefined){if(head!==undefined)state.changed.delete(path);continue;}
  for(const target of referencesV1(path,file.bytes.toString("utf8"),{text:live},worker.facts))if(refersTo.size<COURIER_POLICY_V1.maximumRows)refersTo.add(target);
 }
 const text=(count:number):string=>JSON.stringify({version:1,origin,atMs:nowMs,rows:rows.slice(0,count),leftOut:leftOut+rows.length-count,...refersTo.size===0?{}:{refersTo:[...refersTo].sort()}});
 let count=Math.min(rows.length,COURIER_POLICY_V1.maximumRows);
 while(Buffer.byteLength(text(count))>COURIER_POLICY_V1.maximumAnnouncementBytes)count=Math.floor(count*0.9);
 const content=JSON.stringify([rows.slice(0,count),leftOut+rows.length-count,[...refersTo].sort()]);
 if(content===state.written&&(count===0||nowMs-state.writtenMs<COURIER_POLICY_V1.refreshMilliseconds)||state.written===""&&count===0&&leftOut===0)return;
 await replaceOriginFileV1(worker.store,origin,COURIER_POLICY_V1.announcementName,text(count));
 state.written=content;state.writtenMs=nowMs;
}
