/** 📒️ The fleet journals for the arrival pass, small in memory: every segment is read once, line by line, and then only what it grew by. Of a path only its latest head stays (time, origin, operation, content, base and the start of four earlier contents); arrivals are handed out once, each with the head before it.
 * @see ../🗄️pass/🟦️.ts */
import {closeSync,openSync,readdirSync,readSync,statSync} from "node:fs";
import {join} from "node:path";

export type ArrivalHeadV1=Readonly<{hlc:string;origin:string;operation:string;sha256:string|null;base:string|null}>;
export type ArrivalEventV1=ArrivalHeadV1&Readonly<{path:string;head:ArrivalHeadV1|undefined;baseKnown:boolean}>;
export type ArrivalJournalV1=Readonly<{read(sinceMs:number,signal?:AbortSignal):Promise<readonly ArrivalEventV1[]>;size():number;scripts():readonly string[]}>;

/** 🙈️ Below these nobody looks: git's own files (most of all journaled paths) and the repo's tickets and notes. */
const skipped=[".git/",".🧬semio/"],chunkBytes=1<<20,earlier=4,short=12;

export function arrivalJournalV1(storeRoot:string,horizonMs:number,now:()=>number=Date.now):ArrivalJournalV1{
 const origins=join(storeRoot,"v1","origins"),offsets=new Map<string,number>(),heads=new Map<number,string>(),buffer=Buffer.allocUnsafe(chunkBytes);
 const scripts=new Set<string>();
 let loaded=false;
 const keyOf=(path:string):number=>Number(BigInt(Bun.hash(path))&0x1fffffffffffffn);
 const headOf=(value:string|undefined):(ArrivalHeadV1&{olds:string[]})|undefined=>{
  if(value===undefined)return undefined;
  const[hlc,origin,operation,sha256,base,olds]=value.split("|") as [string,string,string,string,string,string];
  return{hlc,origin,operation,sha256:sha256||null,base:base||null,olds:olds===""?[]:olds.split(",")};
 };
 const absorb=(path:string,event:ArrivalHeadV1):void=>{
  const key=keyOf(path),held=headOf(heads.get(key)),newer=held===undefined||event.hlc>held.hlc,top=newer?event:held!,other=newer?held?.sha256:event.sha256;
  const olds=[...other?[other.slice(0,short)]:[],...held?.olds??[]].slice(0,earlier);
  heads.set(key,`${top.hlc}|${top.origin}|${top.operation}|${top.sha256??""}|${top.base??""}|${olds.join(",")}`);
 };
 const files=():readonly (readonly [string,string])[]=>{
  let names:string[];
  try{names=readdirSync(origins).filter(name=>/^[a-z0-9][a-z0-9-]{0,39}$/u.test(name)).sort();}catch{return [];}
  return names.flatMap(origin=>{try{return readdirSync(join(origins,origin,"segments")).filter(name=>name.endsWith(".jsonl")&&!name.startsWith("._")).sort().map(name=>[origin,join(origins,origin,"segments",name)] as const);}catch{return [];}});
 };
 return{
  size:()=>heads.size,
  scripts:()=>[...scripts],
  async read(sinceMs,signal){
   const fresh:(ArrivalHeadV1&{path:string})[]=[];
   for(const[origin,file]of files()){
    signal?.throwIfAborted();
    let size:number;
    try{const info=statSync(file);if(!offsets.has(file)&&info.mtimeMs<now()-horizonMs)continue;size=info.size;}catch{continue;}
    let offset=offsets.get(file)??0;
    if(size<offset)offset=0;
    if(size===offset){offsets.set(file,offset);continue;}
    const descriptor=openSync(file,"r");
    try{
     let rest=Buffer.alloc(0);
     for(let at=offset;at<size;){
      const count=readSync(descriptor,buffer,0,Math.min(chunkBytes,size-at),at);
      if(count===0)break;
      at+=count;
      const data=rest.length===0?buffer.subarray(0,count):Buffer.concat([rest,buffer.subarray(0,count)]);
      let start=0;
      for(let end=data.indexOf(10,start);end>=0;end=data.indexOf(10,start)){
       let row:{hlc?:string;path?:string;operation?:string;sha256?:string;base?:string|null}|undefined;
       try{row=JSON.parse(data.toString("utf8",start,end)) as typeof row;}catch{}
       offset+=end+1-start;start=end+1;
       const path=row?.path;
       if(typeof row?.hlc!=="string"||typeof path!=="string"||typeof row.operation!=="string"||skipped.some(prefix=>path.startsWith(prefix)))continue;
       if(/\.(?:ts|tsx|mts|js|mjs)$/u.test(path))scripts.add(path);
       const event={hlc:row.hlc,origin,operation:row.operation,sha256:row.sha256??null,base:row.base??null};
       if(loaded||Number(row.hlc.slice(0,13))>=sinceMs)fresh.push({...event,path});else absorb(path,event);
      }
      rest=Buffer.from(data.subarray(start));
     }
    }finally{closeSync(descriptor);}
    offsets.set(file,offset);
    await new Promise<void>(done=>setImmediate(done));
   }
   if(!loaded)Bun.gc(true);
   loaded=true;
   return fresh.sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0).map(event=>{
    const held=headOf(heads.get(keyOf(event.path))),head=held!==undefined&&held.hlc<event.hlc?{hlc:held.hlc,origin:held.origin,operation:held.operation,sha256:held.sha256,base:held.base}:undefined;
    const baseKnown=event.base!==null&&held!==undefined&&(held.sha256===event.base||held.olds.includes(event.base.slice(0,short)));
    absorb(event.path,event);
    return{...event,head,baseKnown};
   });
  }
 };
}
