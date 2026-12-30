/** 🧩️ A change set that arrived in part. The daemon sends an edit at once and holds a new file back, so an importer can reach everybody before the file it names. The hub looks at every sent source after a minute, asks the sender about the files that are missing, tells the author once and writes down how long it lasted. Nothing on live is changed.
 * @see ./🧬️schema/🔣️.json
 * @see ./🔌️adapters/🟦️.ts */
import {compileIgnoreV1,sharedV1} from "../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import {excludedPathV1,referencesV1,type SourceFactsV1,type TreeViewV1} from "../🤝️shared-worktree/🧩️missing-half/🟦️.ts";
import type {ArrivalEventV1} from "../🤝️shared-worktree/🧩️change-group/🛬️arrival/📒️journal/🟦️.ts";
import schema from "./🧬️schema/🔣️.json";
import texts from "./📖️texts/🔣️.json";

export const HALF_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
const P=HALF_POLICY_V1,SOURCE=new RegExp(P.sources,"u");
export type HalfWhereV1="held"|"absent"|"unknown";
export type HalfOpenV1={hlc:string;sender:string;path:string;after:string;before:string|null;sinceMs:number;missing:readonly string[];where:HalfWhereV1;judged:boolean;told:boolean;askedMs:number};
export type HalfRowV1=Readonly<{version:1;atMs:number;hlc:string;sender:string;path:string;state:"half"|"told"|"whole"|"removed"|"forgotten";missing:readonly string[];where:HalfWhereV1;seconds:number}>;
export type HalfStateV1=Map<string,HalfOpenV1>;
export type HalfPortsV1=Readonly<{hub:string;now():number;tells():boolean;ignoreText():string;view:TreeViewV1;content(sha256:string):string|undefined;
 has(machine:string,paths:readonly string[],signal?:AbortSignal):Promise<ReadonlyMap<string,boolean>>;notify(to:string,key:string,en:string,de:string):Promise<"sent"|"already"|"unreachable">;log(row:HalfRowV1):void}>;

const loaders=new Map<string,Bun.Transpiler>();
/** 🔎️ The import statements of a script by the parser of the runtime, so that no text or comment counts; `import type` is read as a plain import, a file that does not parse names nothing. */
export const halfFactsV1:SourceFactsV1={
 imports(path,text){
  const loader=path.endsWith("x")?"tsx":/\.m?js$/u.test(path)?"js":"ts";
  if(!loaders.has(loader))loaders.set(loader,new Bun.Transpiler({loader,trimUnusedImports:false}));
  try{return loaders.get(loader)!.scan(text.replace(/^\s*(?:import|export)\b[^"'`;]*?\bfrom\b/gmu,head=>head.replace(/\btype\s+(?=[{*\p{L}_$])(?!from\b)/gu," "))).imports.map(row=>({specifier:row.path,names:[]}));}catch{return [];}
 },
 exports:()=>({names:[],stars:[],open:true})
};

/** 🩻️ The files a sent text names that live lacks and the text before did not name already; built, ignored and excluded files are never missing. */
export function halfMissingV1(path:string,after:string,before:string|undefined,view:TreeViewV1,ignoreText:string):readonly string[]{
 if(excludedPathV1(path,P.excludedSegments))return [];
 const ignored=compileIgnoreV1(ignoreText),lacking=(text:string):string[]=>referencesV1(path,text,view,halfFactsV1).filter(target=>view.text(target)===undefined&&!excludedPathV1(target,P.excludedSegments)&&sharedV1(target,false,ignored));
 const found=lacking(after);
 if(found.length===0)return found;
 const old=new Set(before===undefined?[]:lacking(before));
 return found.filter(target=>!old.has(target)).sort();
}

const msOf=(hlc:string):number=>Number(hlc.slice(0,13));

/** 📥️ Takes what the journals gained: a sent source of another machine is watched, a newer text of a watched file is judged against the text before the first, a deletion ends the watch. */
export function halfTakeV1(state:HalfStateV1,events:readonly ArrivalEventV1[],ports:Pick<HalfPortsV1,"hub"|"now"|"log">):void{
 for(const event of events){
  const open=state.get(event.path);
  if(event.operation==="delete"){if(open?.judged)ports.log(rowV1(open,"removed",ports.now()));state.delete(event.path);continue;}
  if(event.operation!=="put"||event.sha256===null||!SOURCE.test(event.path)||excludedPathV1(event.path,P.excludedSegments))continue;
  if(open!==undefined){state.set(event.path,{...open,hlc:event.hlc,after:event.sha256});continue;}
  if(event.origin===ports.hub||event.head?.sha256===event.sha256)continue;
  state.set(event.path,{hlc:event.hlc,sender:event.origin,path:event.path,after:event.sha256,before:event.head?.operation==="put"?event.head.sha256:null,sinceMs:msOf(event.hlc),missing:[],where:"unknown",judged:false,told:false,askedMs:0});
 }
}

const rowV1=(open:HalfOpenV1,state:HalfRowV1["state"],now:number):HalfRowV1=>({version:1,atMs:now,hlc:open.hlc,sender:open.sender,path:open.path,state,missing:open.missing,where:open.where,seconds:Math.max(0,Math.round((now-open.sinceMs)/1000))});

/** 🧭️ What the sender's answers mean: one named file it has makes the set held there, all of them absent means that nobody has them. */
export const halfWhereV1=(missing:readonly string[],answers:ReadonlyMap<string,boolean>):HalfWhereV1=>missing.some(path=>answers.get(path)===true)?"held":missing.every(path=>answers.get(path)===false)?"absent":"unknown";

/** ✉️ One message about all halves of one machine that share an answer, in both languages. */
export function halfMessageV1(where:HalfWhereV1,halves:readonly HalfOpenV1[]):Readonly<{en:string;de:string}>{
 const say=(language:"en"|"de"):string=>{
  const fill=(key:keyof typeof texts,values:Readonly<Record<string,string>>):string=>texts[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??`{${name}}`);
  const shown=halves.slice(0,P.toldRows).map(open=>fill("row",{path:open.path,missing:open.missing.slice(0,3).join(", ")})),rest=halves.length-shown.length;
  return fill(where,{count:String(halves.length),time:new Date(Math.min(...halves.map(open=>open.sinceMs))).toISOString().slice(0,16).replace("T"," ")+" UTC",list:[...shown,...rest>0?[fill("more",{count:String(rest)})]:[]].join(" ")});
 };
 return{en:say("en"),de:say("de")};
}

type HalfAskV1={answers?:ReadonlyMap<string,boolean>;done:Promise<void>};
const asks=new WeakMap<HalfStateV1,Map<string,HalfAskV1>>();

/** 🔂️ One look over everything watched. A text is judged once it had a minute to become whole; a half is logged when it is found, when its author is told and when it ends. The senders are asked side by side and waited for `waitMilliseconds` at most: a machine that stays silent is not asked again meanwhile, its halves are judged in the pass after its answer, and the others do not wait for it. */
export async function halfPassV1(ports:HalfPortsV1,state:HalfStateV1,signal?:AbortSignal,waitMilliseconds:number=P.waitMilliseconds):Promise<void>{
 const now=ports.now(),ignoreText=ports.ignoreText(),current=(open:HalfOpenV1):boolean=>state.get(open.path)===open,asked=new Map<string,HalfOpenV1[]>();
 for(const open of [...state.values()]){
  if(now-msOf(open.hlc)<P.completeMilliseconds)continue;
  if(now-open.sinceMs>P.forgetMilliseconds){if(open.judged)ports.log(rowV1(open,"forgotten",now));state.delete(open.path);continue;}
  const after=ports.content(open.after),before=open.before===null?undefined:ports.content(open.before);
  if(after===undefined){if(!open.judged&&now-msOf(open.hlc)>P.contentMilliseconds)state.delete(open.path);continue;}
  const missing=halfMissingV1(open.path,after,before,ports.view,ignoreText);
  if(missing.length===0){if(open.judged)ports.log(rowV1(open,"whole",now));state.delete(open.path);continue;}
  open.missing=missing;
  if(!open.judged||!open.told&&now-open.sinceMs>=P.tellMilliseconds&&now-open.askedMs>=(open.askedMs===0?0:P.againMilliseconds))(asked.get(open.sender)??asked.set(open.sender,[]).get(open.sender)!).push(open);
 }
 const running=asks.get(state)??asks.set(state,new Map()).get(state)!;
 for(const[machine,halves]of asked)if(!running.has(machine)){
  const ask:HalfAskV1={done:Promise.resolve()};running.set(machine,ask);
  ask.done=ports.has(machine,[...new Set(halves.flatMap(open=>open.missing))],signal).catch(()=>new Map<string,boolean>()).then(answers=>{ask.answers=answers;});
 }
 let timer:ReturnType<typeof setTimeout>|undefined;
 await Promise.race([Promise.all([...asked.keys()].map(machine=>running.get(machine)!.done)),new Promise<void>(done=>{timer=setTimeout(done,waitMilliseconds);})]).finally(()=>clearTimeout(timer));
 for(const[machine,halves]of asked){
  signal?.throwIfAborted();
  const answers=running.get(machine)?.answers;
  if(answers===undefined)continue;
  running.delete(machine);
  const due:HalfOpenV1[]=[];
  for(const open of halves.filter(current)){
   open.where=halfWhereV1(open.missing,answers);
   if(!open.judged){open.judged=true;ports.log(rowV1(open,"half",now));}
   if(!open.told&&now-open.sinceMs>=P.tellMilliseconds){open.askedMs=now;due.push(open);}
  }
  if(!ports.tells())continue;
  for(const where of ["held","absent","unknown"] as const){
   const group=due.filter(open=>open.where===where);
   if(group.length===0)continue;
   const text=halfMessageV1(where,group),key=`half-${Bun.hash(group.map(open=>`${open.path}\0${open.missing.join("\0")}`).sort().join("\n")).toString(16)}`;
   const answer=await ports.notify(machine,key,text.en,text.de).catch(()=>"unreachable" as const);
   if(answer!=="unreachable")for(const open of group){open.told=true;ports.log(rowV1(open,"told",now));}
  }
 }
}
