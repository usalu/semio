/** 📇️ An incremental index of the fleet journals `<storeRoot>/v1/origins/<origin>/segments/*.jsonl`: who wrote which content of a path on which base. The first refresh reads the segments that can hold events of the horizon,
 * later ones only what grew. Everything from `now - horizonMs` on is indexed; older events of the read segments stay as the best known predecessors.
 * @see ./🧬️schema/🔣️.json */
import type {Stats} from "node:fs";
import {open,readdir,stat} from "node:fs/promises";
import {join} from "node:path";
import {isEventV1,salvageCorruptLineV1,storePathsV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";
import {yieldingV1} from "../../🛡️resilience/⏳️yielding/🟦️.ts";

/** 🧾️ One indexed journal event of a path. */
export type JournalPutV1=Readonly<{hlc:string;origin:string;operation:"put"|"delete"|"link";sha256:string|null;base:string|null}>;

/** 🗂️ The index: `refresh` reads what is new (`events` counts it, `complete` is false when an origin could not be read, and then no head may be taken as current), `head` and `history` answer per path in hlc order, `paths` lists what changed since a time. */
export type JournalIndexV1=Readonly<{refresh(signal?:AbortSignal):Promise<Readonly<{events:number;complete:boolean}>>;head(path:string):JournalPutV1|undefined;history(path:string):readonly JournalPutV1[];paths(sinceMs:number):readonly string[]}>;

type Segment={ino:number;offset:number;mtimeMs:number;tail:Buffer};

const skewMilliseconds=60_000,tailBytes=64,originPattern=/^[a-z0-9][a-z0-9-]{0,39}$/u,none=Buffer.alloc(0);
const absent=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT";
const msOf=(hlc:string):number=>Number(hlc.slice(0,13));

async function bytesFrom(file:string,from:number,to:number):Promise<Buffer>{
 const handle=await open(file,"r");
 try{
  const data=Buffer.alloc(Math.max(0,to-from));
  let done=0;
  while(done<data.length){const {bytesRead}=await handle.read(data,done,data.length-done,from+done);if(bytesRead===0)break;done+=bytesRead;}
  return data.subarray(0,done);
 }finally{await handle.close();}
}

/** 🏗️ Opens an empty index over a store; it reads nothing until `refresh` and never writes. */
export function journalIndexV1(storeRoot:string,options:Readonly<{horizonMs:number;now?:()=>number}>):JournalIndexV1{
 const {origins}=storePathsV1(storeRoot),now=options.now??Date.now,log=new Map<string,JournalPutV1[]>(),unsorted=new Set<string>(),books=new Map<string,Map<string,Segment>>();
 let queue:Promise<unknown>=Promise.resolve();
 const add=(origin:string,event:FleetEventV1):void=>{
  const put:JournalPutV1={hlc:event.hlc,origin,operation:event.operation==="put"?"put":event.operation==="delete"?"delete":"link",sha256:event.sha256??null,base:event.base},list=log.get(event.path);
  if(list===undefined){log.set(event.path,[put]);return;}
  if(list[list.length-1]!.hlc>put.hlc)unsorted.add(event.path);
  list.push(put);
 };
 const forget=(origin:string):void=>{
  books.delete(origin);
  for(const [path,list] of log){
   const kept=list.filter(put=>put.origin!==origin);
   if(kept.length===0)log.delete(path);else if(kept.length<list.length)log.set(path,kept);
  }
 };
 const history=(path:string):readonly JournalPutV1[]=>{
  const list=log.get(path)??[];
  if(unsorted.delete(path))list.sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0);
  return list;
 };
 async function readOrigin(origin:string,since:number,signal?:AbortSignal):Promise<{events:number;complete:boolean;replaced:boolean}>{
  const directory=join(origins,origin,"segments"),turn=yieldingV1();
  let names:string[];
  try{names=await readdir(directory);}catch(error){return {events:0,complete:absent(error),replaced:false};}
  const book=books.get(origin)??new Map<string,Segment>();
  books.set(origin,book);
  const listed=names.filter(name=>name.endsWith(".jsonl")&&!name.startsWith("._")).sort();
  for(const name of book.keys())if(!listed.includes(name))book.delete(name);
  let events=0,complete=true;
  for(const name of listed){
   signal?.throwIfAborted();
   const file=join(directory,name),known=book.get(name);
   let info:Stats,data:Buffer,from:number;
   try{
    info=await stat(file);
    if(known===undefined&&info.mtimeMs<since-skewMilliseconds)continue;
    if(known!==undefined&&(known.ino!==info.ino||info.size<known.offset))return {events,complete,replaced:true};
    if(known!==undefined&&known.mtimeMs===info.mtimeMs&&known.offset===info.size)continue;
    from=known===undefined?0:known.offset-known.tail.length;
    data=await bytesFrom(file,from,info.size);
   }catch{complete=false;continue;}
   const kept=known?.tail.length??0;
   if(known!==undefined&&!data.subarray(0,kept).equals(known.tail))return {events,complete,replaced:true};
   const found:FleetEventV1[]=[];
   let start=kept;
   for(let end=data.indexOf(10,start);end>=0;end=data.indexOf(10,start)){
    const pause=turn();
    if(pause){await pause;signal?.throwIfAborted();}
    const line=data.toString("utf8",start,end);
    let value:unknown;
    try{value=JSON.parse(line);}catch{}
    if(isEventV1(value))found.push(value as FleetEventV1);
    else if(line!==""){
     if(typeof (value as {version?:unknown}|null|undefined)?.version==="number"){complete=false;break;}
     found.push(...salvageCorruptLineV1(line));
    }
    start=end+1;
   }
   for(const event of found)add(origin,event);
   events+=found.length;
   book.set(name,{ino:info.ino,offset:from+start,mtimeMs:info.mtimeMs,tail:start===0?none:Buffer.from(data.subarray(Math.max(0,start-tailBytes),start))});
  }
  return {events,complete,replaced:false};
 }
 async function read(signal?:AbortSignal):Promise<{events:number;complete:boolean}>{
  signal?.throwIfAborted();
  let names:string[];
  try{names=(await readdir(origins,{withFileTypes:true})).filter(entry=>entry.isDirectory()&&originPattern.test(entry.name)).map(entry=>entry.name).sort();}catch{return {events:0,complete:false};}
  const since=now()-options.horizonMs;
  let events=0,complete=true;
  for(const origin of names){
   let result=await readOrigin(origin,since,signal);
   if(result.replaced){forget(origin);result=await readOrigin(origin,since,signal);}
   events+=result.events;complete&&=result.complete&&!result.replaced;
  }
  return {events,complete};
 }
 return {
  refresh(signal){const turn=queue.then(()=>read(signal));queue=turn.catch(()=>{});return turn;},
  head:path=>history(path).at(-1),
  history,
  paths:sinceMs=>[...log.keys()].filter(path=>log.get(path)!.some(put=>msOf(put.hlc)>=sinceMs)),
 };
}
