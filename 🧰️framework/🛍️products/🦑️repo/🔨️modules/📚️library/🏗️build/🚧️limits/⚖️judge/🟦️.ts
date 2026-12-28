import {readFileSync,statSync} from "node:fs";
import {readdir,readFile} from "node:fs/promises";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {readLimitsFileV1} from "../📁️inventory/🟦️.ts";
import {blobPathV1} from "../../../../🤝️shared-worktree/📒️journal/🟦️.ts";

/** ⚖️ What the named files held before the change: the bytes, or `null` for a file that did not exist. A path that is not a key is unchanged. */
export type LimitsBaseV1=ReadonlyMap<string,Uint8Array|null>;
/** 🧭️ Whether the change made a finding (`new`), made an older one bigger (`worsened`) or only met it (`inherited`, a warning). */
export type LimitsChangeV1="new"|"worsened"|"inherited";

const bytes=(path:string):Uint8Array|null=>{try{return readFileSync(path);}catch{return null;}};
const same=(left:Uint8Array|null,right:Uint8Array|null):boolean=>left===null||right===null?left===right:Buffer.from(left).equals(right);

/** 📁️ The base named by a folder that mirrors the checkout and holds the former content of every named file that had one. */
export const limitsBaseOfFolderV1=(folder:string,paths:readonly string[]):LimitsBaseV1=>new Map(paths.map(path=>[path,bytes(join(folder,path))] as const));

type Event=Readonly<{path:string;hlc:string;sha256?:string;base:string|null}>;

async function events(store:string,origin:string,wanted:ReadonlySet<string>):Promise<Event[]>{
 const directory=join(store,"v1","origins",origin,"segments"),marks=[...wanted].map(path=>JSON.stringify(path));
 const names=(await readdir(directory).catch(()=>[] as string[])).filter(name=>name.endsWith(".jsonl"));
 const segments=await Promise.all(names.map(name=>readFile(join(directory,name),"utf8").catch(()=>"")));
 return segments.flatMap(segment=>segment.split("\n").flatMap(line=>{
  if(!marks.some(mark=>line.includes(mark)))return [];
  try{const event=JSON.parse(line) as Event;return wanted.has(event.path)?[event]:[];}catch{return [];}
 }));
}

/** 📒️ The base the replica journal holds for the changes of this machine since a moment: the content named as base by the first own publication after it, else the live content of a file untouched since then, else the newest published content of any machine. */
export async function limitsBaseOfJournalV1(root:string,machine:Readonly<{store:string;origin:string}>,paths:readonly string[],sinceMs:number):Promise<Readonly<{base:LimitsBaseV1;unknown:readonly string[]}>>{
 const base=new Map<string,Uint8Array|null>(),unknown:string[]=[],wanted=new Set(paths),open=new Set<string>();
 const content=(path:string,sha256:string|null):void=>{
  if(sha256===null){base.set(path,null);return;}
  const found=bytes(blobPathV1(machine.store,sha256));
  if(found===null)unknown.push(path);
  base.set(path,found);
 };
 const own=(await events(machine.store,machine.origin,wanted)).sort((a,b)=>a.hlc<b.hlc?-1:1);
 for(const path of paths){
  const first=own.find(event=>event.path===path&&Number(event.hlc.split("-")[0])>=sinceMs);
  if(first!==undefined){content(path,first.base);continue;}
  const live=statSync(join(root,path),{throwIfNoEntry:false});
  if(live!==undefined&&live.mtimeMs<sinceMs)continue;
  open.add(path);
 }
 if(open.size){
  const newest=new Map<string,Event>();
  let origins:string[]=[];
  origins=await readdir(join(machine.store,"v1","origins")).catch(()=>[]);
  for(const event of (await Promise.all(origins.map(origin=>events(machine.store,origin,open)))).flat()){const old=newest.get(event.path);if(old===undefined||old.hlc<event.hlc)newest.set(event.path,event);}
  for(const path of open){
   const event=newest.get(path);
   if(event===undefined){base.set(path,null);continue;}
   content(path,event.sha256??null);
   if(same(base.get(path)??null,bytes(join(root,path))))base.delete(path);
  }
 }
 return {base,unknown};
}

/** 📖️ Reads a checkout as it was before the change. */
export const limitsBaseReadV1=(root:string,base:LimitsBaseV1)=>(path:string):Uint8Array|null=>base.has(path)?base.get(path)!:readLimitsFileV1(root,path,policy.limits.maximumFileBytes);

/** 📏️ Judges a measure that is over its limit against what it was before: `before` is `undefined` when it did not exist. */
export const limitsMeasureChangeV1=(value:number,limit:number,before:number|undefined):LimitsChangeV1=>before===undefined||before<=limit?"new":value>before?"worsened":"inherited";
