import snapshotSchema from "../🧬️schema/📸️snapshot.json" with {type:"json"};
import {lstat,readdir} from "node:fs/promises";
import type {BigIntStats} from "node:fs";
import {join} from "node:path";
import {churnLanguagesV1,churnProtocolV1,concurrentEditV1,retryOnConcurrentEditV1,type ChurnOptionsV1,type ConcurrentEditReasonV1} from "../🟦️.ts";

const protocol=Object.freeze(JSON.parse(JSON.stringify(snapshotSchema.definitions.Protocol.const)) as Readonly<{version:1;concurrency:number;maximumEntries:number;maximumDepth:number;texts:Readonly<Record<string,Readonly<{settle:string}>>>}>);

/** 📸️ The closed numbers and EN/DE texts of the stable snapshot, exactly as the schema declares them. */
export function stableTreeProtocolV1():typeof protocol{return protocol;}
/** 📣️ One announced wait: the entry that was edited last, how long ago, and how long the snapshot waits, rendered in every selected language. */
export type StableTreeEventV1=Readonly<{phase:"settle";path:string;ageMs:number;delayMs:number;text:string}>;
/** 🎛️ The ports of one observation: the clock, the settle window (and the wait for it, which is real time even when the retry pauses of the churn policy are replaced) and the walk concurrency, the progress report, and the cancellation and retry ports of the churn policy. */
export type StableTreeOptionsV1=ChurnOptionsV1&Readonly<{settleMilliseconds?:number;concurrency?:number;now?:()=>number;include?:(path:string)=>boolean;onSettle?:(event:StableTreeEventV1)=>void;settleSleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>;
/** 🌳️ A consistent snapshot: the value consumed from every file, the directories that were listed and how many attempts it took. */
export type StableTreeV1<T>=Readonly<{files:ReadonlyMap<string,T>;directories:readonly string[];attempts:number}>;

export type StableTreeEntryV1=Readonly<{kind:"file"|"link"|"directory"|"other";bytes:number;mode:number;links:number}>;
type EntryV1=StableTreeEntryV1&Readonly<{stamp:string;identity:string;newestMs:number}>;
type WalkV1=Readonly<{files:Map<string,EntryV1>;directories:Map<string,Readonly<EntryV1&{names:string}>>;newestMs:number;newestPath:string}>;
type WalkPortV1=Readonly<{root:string;options:StableTreeOptionsV1;leaf?:(path:string)=>boolean}>;
const stampOf=(row:BigIntStats):EntryV1=>({kind:row.isFile()?"file":row.isSymbolicLink()?"link":row.isDirectory()?"directory":"other",bytes:Number(row.size),mode:Number(row.mode),links:Number(row.nlink),stamp:[row.dev,row.ino,row.mode,row.nlink,row.size,row.mtimeNs,row.ctimeNs].join(":"),identity:row.dev+":"+row.ino,newestMs:Number((row.mtimeNs>row.ctimeNs?row.mtimeNs:row.ctimeNs)/1000000n)});

async function finishBatch(work:readonly Promise<void>[]):Promise<void>{
 try{await Promise.all(work);}
 catch(error){await Promise.allSettled(work);throw error;}
}

async function walk(roots:readonly string[],options:StableTreeOptionsV1,concurrency:number,leaf?:(path:string)=>boolean,expected?:WalkV1):Promise<WalkV1>{
 const files=new Map<string,EntryV1>(),directories=new Map<string,EntryV1&{names:string}>();
 let newestMs=0,newestPath="",fileCount=0,directoryCount=0,level=roots.map(root=>({path:root,depth:0}));
 const note=(path:string,entry:EntryV1):void=>{if(entry.newestMs>=newestMs){newestMs=entry.newestMs;newestPath=path;}if(fileCount+directoryCount>protocol.maximumEntries)throw Error("Bounded stable tree entry count required");};
 while(level.length){
  options.signal?.throwIfAborted();
  const next:{path:string;depth:number}[]=[];
  for(let at=0;at<level.length;at+=concurrency)await finishBatch(level.slice(at,at+concurrency).map(async({path,depth})=>{
   const row=await lstat(path,{bigint:true});
   if(!row.isDirectory()||leaf?.(path)){
    const entry=stampOf(row);
    fileCount++;
    if(expected){
     const prior=expected.files.get(path);
     if(!prior)throw concurrentEditV1("appeared",path,undefined,"snapshot");
     if(prior.stamp!==entry.stamp)throw concurrentEditV1(prior.identity!==entry.identity?"identity":"bytes",path,undefined,"snapshot");
    }else files.set(path,entry);
    note(path,entry);
    return;
   }
   if(depth>=protocol.maximumDepth)throw Error("Bounded stable tree depth required");
   const names=(await readdir(path)).sort(),entry={...stampOf(row),names:names.join("\0")};
   directoryCount++;
   if(expected){
    const prior=expected.directories.get(path);
    if(!prior)throw concurrentEditV1("appeared",path,undefined,"snapshot");
    if(prior.stamp!==entry.stamp||prior.names!==entry.names)throw concurrentEditV1("roster",path,undefined,"snapshot");
   }else directories.set(path,entry);
   note(path,entry);
   for(const name of names){const child=join(path,name);if(options.include?.(child)!==false)next.push({path:child,depth:depth+1});}
  }));
  level=next;
 }
 if(expected&&(fileCount!==expected.files.size||directoryCount!==expected.directories.size))throw concurrentEditV1("roster",roots[0]!,undefined,"snapshot");
 return{files,directories,newestMs,newestPath};
}

function differ(left:WalkV1,right:WalkV1):void{
 for(const[path,entry]of left.files){const other=right.files.get(path);if(other===undefined)throw concurrentEditV1("vanished",path,undefined,"snapshot");if(other.stamp!==entry.stamp)throw concurrentEditV1(other.identity!==entry.identity?"identity":"bytes",path,undefined,"snapshot");}
 for(const path of right.files.keys())if(!left.files.has(path))throw concurrentEditV1("appeared",path,undefined,"snapshot");
 for(const[path,entry]of left.directories){const other=right.directories.get(path);if(other===undefined)throw concurrentEditV1("vanished",path,undefined,"snapshot");if(other.stamp!==entry.stamp||other.names!==entry.names)throw concurrentEditV1("roster",path,undefined,"snapshot");}
 for(const path of right.directories.keys())if(!left.directories.has(path))throw concurrentEditV1("appeared",path,undefined,"snapshot");
}

/** 💬️ The notice that a snapshot waits for an entry edited a moment ago, in every selected language. */
export function stableTreeSettleTextV1(path:string,ageMs:number,delayMs:number,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 return churnLanguagesV1(environment).map(language=>protocol.texts[language]!.settle.replace(/\{([a-z]+)\}/gu,(_,name:string)=>String({path,age:ageMs,delay:delayMs}[name as "path"|"age"|"delay"]))).join("\n");
}

const pause=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise((accept,reject)=>{
 if(signal?.aborted){reject(signal.reason);return;}
 const timer=setTimeout(()=>{signal?.removeEventListener("abort",abort);accept();},milliseconds),abort=():void=>{clearTimeout(timer);reject(signal!.reason);};
 signal?.addEventListener("abort",abort,{once:true});
});

async function confirmWalk(first:WalkV1,observe:()=>Promise<WalkV1>,options:StableTreeOptionsV1):Promise<void>{
 const second=await observe();
 differ(first,second);
 if(await settleWalk(first,second,options))differ(second,await observe());
}

async function settleWalk(first:WalkV1,second:WalkV1,options:StableTreeOptionsV1):Promise<boolean>{
 const settle=options.settleMilliseconds??churnProtocolV1().settleMilliseconds,now=options.now??Date.now;
 const newestMs=Math.max(first.newestMs,second.newestMs),wait=Math.min(settle,newestMs+settle-now());
 if(wait<=0)return false;
 const age=Math.max(0,now()-newestMs),path=second.newestMs>=first.newestMs?second.newestPath:first.newestPath;
 const text=stableTreeSettleTextV1(path,age,wait,options.environment??process.env);
 (options.onSettle??(event=>{try{process.stderr.write(event.text+"\n");}catch{}}))(Object.freeze({phase:"settle",path,ageMs:age,delayMs:wait,text}));
 await(options.settleSleep??pause)(wait,options.signal);
 return true;
}

type StableTreeRosterV1=Readonly<{entries:ReadonlyMap<string,StableTreeEntryV1>;directories:ReadonlySet<string>}>;

/** 🔎️ Confirms two physical rosters around a shared bulk observation window. */
export async function inspectStableTreePairV1<T>(left:WalkPortV1,right:WalkPortV1,consume:(left:StableTreeRosterV1,right:StableTreeRosterV1)=>Promise<T>,onTiming?:(stage:"inventory"|"bytes"|"confirmation",milliseconds:number)=>void):Promise<T>{
 const ports=[left,right] as const;
 const inspect=(port:WalkPortV1,expected?:WalkV1)=>walk([port.root],port.options,port.options.concurrency??protocol.concurrency,port.leaf,expected);
 const pair=async<R>(run:(port:WalkPortV1,index:number)=>Promise<R>)=>{
  const pending=ports.map(run);
  try{return await Promise.all(pending);}
  catch(error){await Promise.allSettled(pending);throw error;}
 };
 let started=performance.now();
 const first=await pair(port=>inspect(port));
 onTiming?.("inventory",performance.now()-started);
 const roster=({files,directories}:WalkV1):StableTreeRosterV1=>({entries:files,directories:new Set(directories.keys())});
 started=performance.now();
 const value=await consume(roster(first[0]!),roster(first[1]!));
 onTiming?.("bytes",performance.now()-started);
 if(value===undefined)return value;
 started=performance.now();
 await pair(async(port,index)=>{
  const initial=first[index]!,confirmed=await inspect(port,initial);
  if(await settleWalk(initial,confirmed,port.options))await inspect(port,initial);
  port.options.signal?.throwIfAborted();
 });
 onTiming?.("confirmation",performance.now()-started);
 return value;
}

/** 🔒️ Observes the trees under `roots` as ONE state: lists them, consumes every file exactly once (a file whose identity did not change since an earlier attempt keeps its value), lists them again and requires both listings to agree to the byte of every stamp, and waits out entries edited within the settle window before a third listing confirms. A difference is a concurrent edit of the `snapshot` layer, so the whole observation runs again as the churn policy declares (bounded, EN/DE announced, cancellable); a raw filesystem error of a vanished entry is classified by the same policy. A run that consumes the returned values never mixes two tree states. */
export async function observeStableTreeV1<T>(roots:readonly string[]|(()=>Promise<readonly string[]>),consume:(path:string)=>Promise<T>,options:StableTreeOptionsV1&Readonly<{leaf?:(path:string)=>boolean;prepareRetry?:(roster:StableTreeRosterV1)=>Promise<void>}>={}):Promise<StableTreeV1<T>>{
 const settle=options.settleMilliseconds??churnProtocolV1().settleMilliseconds,concurrency=options.concurrency??protocol.concurrency,now=options.now??Date.now;
 const kept=new Map<string,Readonly<{stamp:string;settled:boolean;value:T}>>();
 let previouslyObserved=false;
 const inspect=async()=>walk(typeof roots==="function"?await roots():roots,options,concurrency,options.leaf);
 return retryOnConcurrentEditV1("snapshot",async attempt=>{
  const first=await inspect(),values=new Map<string,T>(),paths=[...first.files.keys()].sort();
  if(previouslyObserved){
   for(const path of kept.keys())if(!first.files.has(path))kept.delete(path);
   await options.prepareRetry?.({entries:first.files,directories:new Set(first.directories.keys())});
  }
  previouslyObserved=true;
  for(let at=0;at<paths.length;at+=concurrency)await finishBatch(paths.slice(at,at+concurrency).map(async path=>{
   options.signal?.throwIfAborted();
   const entry=first.files.get(path)!,prior=kept.get(path);
   if(prior&&prior.stamp===entry.stamp&&prior.settled){values.set(path,prior.value);return;}
   const value=await consume(path);values.set(path,value);kept.set(path,{stamp:entry.stamp,settled:entry.newestMs<now()-settle,value});
  }));
  await confirmWalk(first,inspect,options);
  return Object.freeze({files:new Map(paths.map(path=>[path,values.get(path)!])),directories:Object.freeze([...first.directories.keys()].sort()),attempts:attempt});
 },options);
}
