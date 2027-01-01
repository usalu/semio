import {closeSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,type Dirent} from "node:fs";
import {join} from "node:path";
import {parseHlcV1,salvageCorruptLineV1,storePathsV1,winsV1,type FleetEventV1} from "../../../📒️journal/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎟️ One event of one file as the store tells it: its clock, its operation and, of a put, the sum of its text. */
export type KeptEventV1=readonly [hlc:string,operation:string,sha256?:string];

/** 🎚️ How long one question may read and how long its answer stays fresh.
 * @see ./🧬️schema/🔣️.json `Policy` */
export type KeptLimitsV1=Readonly<{freshMilliseconds:number;limitMilliseconds:number}>;

/** 🔭️ What is known by now: the events of a file, the time before which unread journals can still hold some, the clock of the snapshot that is not read yet, and the bytes this process has read. */
export type KeptViewV1=Readonly<{events:(path:string)=>readonly KeptEventV1[];newest:(path:string)=>KeptEventV1|undefined;unreadUntilMs:number;unreadBase:string|undefined;readBytes:number}>;

type Base=Readonly<{file:string;hlc:string;offset:number;done:boolean}>;
type Kept={version:1;storeRoot:string;name:string;first:Record<string,string>;segments:Record<string,number>;base:Base|null;events:Record<string,KeptEventV1[]>};
type Segment=Readonly<{key:string;file:string;size:number;mtimeMs:number}>;
type State={kept:Kept;pending:Segment[];since:number;spentMs:number;readBytes:number;unkept:number;changed:boolean};

const policy=schema.definitions.Policy.const,segmentPattern=/^\d{12}\.jsonl$/u,snapshotEntry=/^([^"]+)","operation":"([a-z]+)"(?:,"sha256":"([0-9a-f]{64})")?/u,entryBytes=256;
const states=new Map<string,State>(),decoder=new TextDecoder();
const absent=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT"||(error as {code?:string}).code==="ENOTDIR";

function entries(directory:string):Dirent[]{
 try{return readdirSync(directory,{withFileTypes:true});}catch(error){if(absent(error))return [];throw error;}
}

function segmentsOf(storeRoot:string):Segment[]{
 const {origins}=storePathsV1(storeRoot),named=entries(origins).filter(entry=>entry.isDirectory()).map(entry=>entry.name);
 if(named.length===0)throw Error(`ENOENT: ${origins}`);
 return named.flatMap(origin=>entries(join(origins,origin,"segments")).filter(entry=>segmentPattern.test(entry.name)).flatMap(entry=>{
  const file=join(origins,origin,"segments",entry.name);
  try{const {size,mtimeMs}=statSync(file);return [{key:`${origin}/${entry.name}`,file,size,mtimeMs}];}catch(error){if(absent(error))return [];throw error;}
 })).sort((left,right)=>right.mtimeMs-left.mtimeMs);
}

function newestSnapshot(storeRoot:string):Base|null{
 const base=storePathsV1(storeRoot).snapshots;
 let newest:Base|null=null;
 for(const origin of entries(base))if(origin.isDirectory())for(const entry of entries(join(base,origin.name))){
  if(!entry.name.endsWith(".json"))continue;
  const hlc=entry.name.slice(0,-".json".length);
  if(newest===null||hlc>newest.hlc)newest={file:join(base,origin.name,entry.name),hlc,offset:0,done:false};
 }
 return newest;
}

function load(file:string,storeRoot:string,name:string):Kept{
 try{
  const kept=JSON.parse(readFileSync(file,"utf8")) as Kept;
  if(kept.version===1&&kept.storeRoot===storeRoot&&kept.name===name&&[kept.first,kept.segments].every(value=>value!==null&&typeof value==="object")&&kept.events!==null&&typeof kept.events==="object"&&kept.base!==undefined)return kept;
 }catch{}
 return {version:1,storeRoot,name,first:{},segments:{},base:null,events:{}};
}

function store(file:string,state:State):void{
 if(!state.changed&&state.unkept<policy.worthBytes)return;
 const next=`${file}.${process.pid}`;
 try{mkdirSync(join(file,".."),{recursive:true});writeFileSync(next,JSON.stringify(state.kept));renameSync(next,file);state.changed=false;state.unkept=0;}catch{rmSync(next,{force:true});}
}

function add(state:State,path:string,event:KeptEventV1):void{
 const events=Object.hasOwn(state.kept.events,path)?state.kept.events[path]!:state.kept.events[path]=[];
 if(events.some(([hlc])=>hlc===event[0]))return;
 events.push(event);
 state.changed=true;
}

function bytes(state:State,file:string,offset:number,length:number):Buffer{
 const descriptor=openSync(file,"r"),buffer=Buffer.allocUnsafe(length);
 try{
  let held=0;
  for(let read=-1;read!==0&&held<length;held+=read)read=readSync(descriptor,buffer,held,length-held,offset+held);
  state.readBytes+=held;state.unkept+=held;
  return buffer.subarray(0,held);
 }finally{closeSync(descriptor);}
}

const nameOf=(path:string):string=>path.slice(path.lastIndexOf("/")+1);

function readSegment(state:State,{key,file,size}:Segment):void{
 const {kept}=state,offset=kept.segments[key]??0,data=bytes(state,file,offset,size-offset),whole=data.lastIndexOf(10)+1,needle=`${JSON.stringify(kept.name).slice(1)},`;
 for(let at=data.indexOf(needle);at>=0&&at<whole;){
  const end=data.indexOf(10,at),line=data.toString("utf8",data.lastIndexOf(10,at)+1,end);
  let events:readonly FleetEventV1[];
  try{events=[JSON.parse(line) as FleetEventV1];}catch{events=salvageCorruptLineV1(line);}
  for(const event of events)if(typeof event.path==="string"&&nameOf(event.path)===kept.name){const {sha256}=event as {sha256?:string};add(state,event.path,sha256===undefined?[event.hlc,event.operation]:[event.hlc,event.operation,sha256]);}
  at=data.indexOf(needle,end);
 }
 kept.segments[key]=offset+whole;
}

function readBase(state:State,base:Base):Base{
 const from=Math.max(0,base.offset-policy.tailBytes),data=bytes(state,base.file,from,policy.chunkBytes+policy.tailBytes),needle=`${JSON.stringify(state.kept.name).slice(1)}:{"hlc":"`;
 for(let at=data.indexOf(needle);at>=0;at=data.indexOf(needle,at+1)){
  const start=data.lastIndexOf(34,at-1),begin=at+Buffer.byteLength(needle),entry=snapshotEntry.exec(data.toString("utf8",begin,begin+entryBytes));
  if(start<0||entry===null)continue;
  const path=JSON.parse(decoder.decode(data.subarray(start,at))+JSON.stringify(state.kept.name).slice(1)) as string;
  if(nameOf(path)===state.kept.name)add(state,path,entry[3]===undefined?[entry[1]!,entry[2]!]:[entry[1]!,entry[2]!,entry[3]]);
 }
 const end=from+data.length,done=data.length<policy.chunkBytes+policy.tailBytes;
 if(done)state.changed=true;
 return {...base,offset:end,done};
}

function open(file:string,storeRoot:string,name:string,limits:KeptLimitsV1):State{
 const now=performance.now(),known=states.get(file);
 if(known!==undefined&&known.kept.storeRoot===storeRoot&&now-known.since<limits.freshMilliseconds)return known;
 const kept=known!==undefined&&known.kept.storeRoot===storeRoot?known.kept:load(file,storeRoot,name),segments=segmentsOf(storeRoot),present=new Set(segments.map(({key})=>key)),first:Record<string,string>={};
 for(const key of Object.keys(kept.segments))if(!present.has(key))delete kept.segments[key];
 for(const {key} of segments){const [origin,segment]=key.split("/") as [string,string];if(first[origin]===undefined||segment<first[origin])first[origin]=segment;}
 const retired=JSON.stringify(Object.entries(first).sort())!==JSON.stringify(Object.entries(kept.first).sort());
 for(const {key,size} of segments)if((kept.segments[key]??0)>size)delete kept.segments[key];
 if(retired||kept.base===null||!kept.base.done)kept.base=((newest):Base|null=>newest!==null&&newest.hlc===kept.base?.hlc?kept.base:newest)(newestSnapshot(storeRoot));
 kept.first=first;
 const state:State={kept,pending:segments.filter(({key,size})=>(kept.segments[key]??0)<size),since:now,spentMs:0,readBytes:known?.readBytes??0,unkept:known?.unkept??0,changed:retired||(known?.changed??false)};
 states.set(file,state);
 return state;
}

/** 📇️ Reads what the fleet's store tells about all files of one name, newest journals first, until `settled` says that enough is known or the limit in time is reached, and keeps it in `.cache`: no byte of a journal is read twice by this machine, and a question that was cut off is gone on with by the next one. The newest snapshot is read once, and a newer one only after the first journal of a machine has changed, so that a journal retired before this machine read it is not missed. Commands that write at the same time replace each other's file whole: what the last one had not read is read again.
 * @see ./🧬️schema/🔣️.json */
export function readFleetEventsV1(worktree:string,storeRoot:string,name:string,settled:(view:KeptViewV1)=>boolean,limits:KeptLimitsV1=policy):KeptViewV1{
 const file=join(worktree,".cache","f","deletion-query",`${name}.json`),state=open(file,storeRoot,name,limits),started=performance.now(),{kept}=state;
 const view=():KeptViewV1=>({
  events:path=>Object.hasOwn(kept.events,path)?kept.events[path]!:[],
  newest:path=>(Object.hasOwn(kept.events,path)?kept.events[path]!:[]).reduce<KeptEventV1|undefined>((best,event)=>winsV1(event[0],best?.[0])?event:best,undefined),
  unreadUntilMs:state.pending.length===0?Number.NEGATIVE_INFINITY:state.pending[0]!.mtimeMs+policy.clockSlackMilliseconds,
  unreadBase:kept.base===null||kept.base.done?undefined:kept.base.hlc,
  readBytes:state.readBytes
 });
 const allowed=():boolean=>state.spentMs+performance.now()-started<limits.limitMilliseconds&&!settled(view());
 while(state.pending.length>0&&allowed()){
  try{readSegment(state,state.pending[0]!);}catch(error){if(!absent(error))throw error;}
  state.pending.shift();
 }
 while(state.pending.length===0&&kept.base!==null&&!kept.base.done&&allowed())try{kept.base=readBase(state,kept.base);}catch(error){if(!absent(error))throw error;kept.base=newestSnapshot(storeRoot);}
 state.spentMs+=performance.now()-started;
 store(file,state);
 return view();
}

/** ⏱️ The time of a clock in milliseconds. */
export const clockMsV1=(hlc:string):number=>parseHlcV1(hlc).ms;
