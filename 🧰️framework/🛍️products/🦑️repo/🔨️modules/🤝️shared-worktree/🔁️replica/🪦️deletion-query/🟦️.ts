import reachSchema from "../../../📚️library/🏗️build/🌐️remote-cache/🛜️store-reach/🧬️schema/🔣️.json" with {type:"json"};
import {closeSync,openSync,readFileSync,readSync,readdirSync,statSync,type Dirent} from "node:fs";
import {join} from "node:path";
import {parseHlcV1,salvageCorruptLineV1,storePathsV1,winsV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";

/** ❓️ One file to ask about: its repository path and when it was last written on this machine (mtime in milliseconds). */
export type DeletionQuestionV1=Readonly<{path:string;writtenMs:number}>;

/** ⚰️ `answered` names the paths whose newest fleet event is a delete that the file has not been written after; `no-replica` is a tree without a replica; `unreachable` is a replica whose store cannot be read, so nothing is known. */
export type DeletionAnswerV1=Readonly<{kind:"answered";deleted:ReadonlySet<string>}>|Readonly<{kind:"no-replica"}>|Readonly<{kind:"unreachable";reason:string}>;

type Fate=Readonly<{hlc:string;operation:string}>;

const segmentPattern=/^\d{12}\.jsonl$/u,clockSlackMilliseconds=60_000,chunkBytes=8<<20,entryBytes=128,keptBytes=4096;
const absent=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT"||(error as {code?:string}).code==="ENOTDIR";

function entries(directory:string):Dirent[]{
 try{return readdirSync(directory,{withFileTypes:true});}catch(error){if(absent(error))return [];throw error;}
}

function keep(fates:Map<string,Fate>,path:string,fate:Fate):void{
 if(winsV1(fate.hlc,fates.get(path)?.hlc))fates.set(path,fate);
}

function segment(data:Buffer,paths:readonly string[],fates:Map<string,Fate>):void{
 for(const path of paths){
  const needle=`"path":${JSON.stringify(path)},`;
  for(let at=data.indexOf(needle);at>=0;){
   const end=data.indexOf(10,at);
   if(end<0)break;
   const line=data.toString("utf8",data.lastIndexOf(10,at)+1,end);
   let events:readonly FleetEventV1[];
   try{events=[JSON.parse(line) as FleetEventV1];}catch{events=salvageCorruptLineV1(line);}
   for(const event of events)if(event.path===path)keep(fates,path,event);
   at=data.indexOf(needle,end);
  }
 }
}

function journals(storeRoot:string,origins:readonly string[],paths:readonly string[],sinceMs:number,fates:Map<string,Fate>):void{
 for(const origin of origins){
  const directory=join(storePathsV1(storeRoot).origins,origin,"segments");
  for(const entry of entries(directory)){
   if(!segmentPattern.test(entry.name))continue;
   const file=join(directory,entry.name);
   try{if(statSync(file).mtimeMs+clockSlackMilliseconds>=sinceMs)segment(readFileSync(file),paths,fates);}catch(error){if(!absent(error))throw error;}
  }
 }
}

function newestSnapshot(storeRoot:string):Readonly<{file:string;hlc:string}>|undefined{
 const base=storePathsV1(storeRoot).snapshots;
 let newest:Readonly<{file:string;hlc:string}>|undefined;
 for(const origin of entries(base))if(origin.isDirectory())for(const entry of entries(join(base,origin.name))){
  if(!entry.name.endsWith(".json"))continue;
  const hlc=entry.name.slice(0,-".json".length);
  if(newest===undefined||hlc>newest.hlc)newest={file:join(base,origin.name,entry.name),hlc};
 }
 return newest;
}

function snapshot(file:string,paths:readonly string[],fates:Map<string,Fate>):void{
 const needles=paths.map(path=>({path,needle:Buffer.from(`${JSON.stringify(path)}:{"hlc":"`)})),buffer=Buffer.allocUnsafe(chunkBytes+keptBytes),descriptor=openSync(file,"r");
 try{
  for(let held=0;;){
   const read=readSync(descriptor,buffer,held,chunkBytes,null),data=buffer.subarray(0,held+read);
   for(const {path,needle} of needles){
    const at=data.indexOf(needle);
    if(at<0)continue;
    const entry=/^([^"]+)","operation":"([a-z]+)"/u.exec(data.toString("utf8",at+needle.length,at+needle.length+entryBytes));
    if(entry!==null)keep(fates,path,{hlc:entry[1]!,operation:entry[2]!});
   }
   if(read===0)break;
   held=Math.min(data.length,keptBytes);
   buffer.copyWithin(0,data.length-held,data.length);
  }
 }finally{closeSync(descriptor);}
}

/** 🪦️ Asks the store of this tree's replica, read-only, which of the given files the fleet has deleted and nobody wrote since: the journal segments written since the oldest file, then the newest snapshot (which keeps the deletes of retired segments) for the files it could still cover. Memory stays bounded by one segment or one chunk, and the local register of the replica is never loaded.
 * @see ../../../📚️library/🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🪦️deleted/🧫️fixtures/🔣️.json
 * @see ../../📒️journal/🟦️.ts */
export function fleetDeletionsSyncV1(worktree:string,questions:readonly DeletionQuestionV1[]):DeletionAnswerV1{
 try{
  let machine:string;
  try{machine=readFileSync(join(worktree,".cache","f","machine.json"),"utf8");}catch(error){if(absent(error))return {kind:"no-replica"};throw error;}
  if(process.env.SEMIO_FLEET_STORE_ROOT===reachSchema.definitions.Policy.const.unreachableRoot)return {kind:"unreachable",reason:"fleet store unavailable"};
  const storeRoot=(JSON.parse(machine) as {storeRoot?:unknown}).storeRoot;
  if(typeof storeRoot!=="string"||storeRoot==="")throw Error("machine.json: storeRoot");
  const origins=entries(storePathsV1(storeRoot).origins).filter(entry=>entry.isDirectory()).map(entry=>entry.name);
  if(origins.length===0)throw Error(`ENOENT: ${storePathsV1(storeRoot).origins}`);
  const fates=new Map<string,Fate>(),paths=questions.map(question=>question.path);
  journals(storeRoot,origins,paths,Math.min(...questions.map(question=>question.writtenMs)),fates);
  const base=newestSnapshot(storeRoot);
  if(base!==undefined){
   const covered=questions.filter(question=>question.writtenMs<=parseHlcV1(base.hlc).ms&&!winsV1(fates.get(question.path)?.hlc??"",base.hlc)).map(question=>question.path);
   if(covered.length>0)snapshot(base.file,covered,fates);
  }
  return {kind:"answered",deleted:new Set(questions.filter(question=>{const fate=fates.get(question.path);return fate?.operation==="delete"&&question.writtenMs<=parseHlcV1(fate.hlc).ms;}).map(question=>question.path))};
 }catch(error){return {kind:"unreachable",reason:error instanceof Error?error.message:String(error)};}
}
