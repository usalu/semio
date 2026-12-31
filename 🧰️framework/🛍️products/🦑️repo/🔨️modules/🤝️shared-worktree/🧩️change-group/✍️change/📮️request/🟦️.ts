/** 📮️ The wish of an author that a named set leaves: kept beside the set until a worker has answered, so that nobody has to wait at the command and nothing is forgotten when it ends.
 * @see ./🧬️schema/🔣️.json
 * @see ./📜️script.ts */
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {aliveV1,appendGroupEventV1,CHANGE_GROUP_POLICY_V1,groupEventsV1,groupHashV1,liveBytesV1,openGroupsV1,type OpenGroupV1} from "../../🟦️.ts";
import {GATE_POLICY_V1} from "../../🚦️gate/🟦️.ts";
import {guardModeV1} from "../../🛡️guard/🎚️switch/🟦️.ts";
import catalogue from "./📖️texts/🔣️.json";

export type ChangeWishV1=Readonly<{version:1;author:string;language:"en"|"de";atMs:number;pid:number;told:boolean;contents:Readonly<Record<string,string|null>>}>;
export type ChangeWishTextV1=keyof typeof catalogue.messages;
/** 🗣️ One text of a wish in both languages. */
export function changeWishTextV1(key:ChangeWishTextV1,values:Readonly<Record<string,string|number>>={}):Readonly<{en:string;de:string}>{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(all,name:string)=>String(values[name]??all));
 return{en:fill(catalogue.messages[key].en),de:fill(catalogue.messages[key].de)};
}

const fileOf=(root:string,group:string):string=>join(root,".cache","f","groups",group,"publish.json");
/** 🧾️ The hash of every member as it lies in the tree now. */
export const changeContentsV1=(root:string,paths:readonly string[]):Readonly<Record<string,string|null>>=>Object.fromEntries([...paths].sort().map(path=>{const bytes=liveBytesV1(root,path);return[path,bytes===null?null:groupHashV1(bytes)];}));
export function readChangeWishV1(root:string,group:string):ChangeWishV1|undefined{try{return JSON.parse(readFileSync(fileOf(root,group),"utf8")) as ChangeWishV1;}catch{return undefined;}}
export function writeChangeWishV1(root:string,group:string,wish:ChangeWishV1):void{const file=fileOf(root,group),temporary=`${file}.${process.pid}.tmp`;mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify(wish));renameSync(temporary,file);}
export const dropChangeWishV1=(root:string,group:string):void=>rmSync(fileOf(root,group),{force:true});

/** 🔎️ The named sets somebody has to look at now: one whose wish has no living process, or one that has waited without a wish for the notice time and whose author has not been told. */
export function changesDueV1(root:string,now:number=Date.now(),alive:(pid:number)=>boolean=aliveV1):readonly OpenGroupV1[]{
 return openGroupsV1(groupEventsV1(root)).filter(group=>{
  if(group.guard||group.pid!==0)return false;
  const wish=readChangeWishV1(root,group.group);
  return wish===undefined?!group.noticed&&now-(group.heldSinceMs??group.openedMs)>=CHANGE_GROUP_POLICY_V1.noticeMilliseconds:!alive(wish.pid);
 });
}

/** 🔌️ What one look at a set needs: the command `publish` in the name of its author, the message to the author (`false` when it could not be sent) and the clock. */
export type ChangeRetryPortsV1=Readonly<{publish(author:string,language:"en"|"de"):Promise<Readonly<{code:number;lines:readonly string[]}>>;tell(author:string,text:Readonly<{en:string;de:string}>):Promise<boolean>;now?:()=>number}>;

/** 🔂️ One look at a set that is due: tries a wish again and tells the author how it ended, once that it waits for a worker, or that the set was edited or forgotten. An unsent message is tried again at the next look. */
export async function retryChangeV1(root:string,id:string,ports:ChangeRetryPortsV1):Promise<void>{
 const now=ports.now??Date.now,find=():OpenGroupV1|undefined=>openGroupsV1(groupEventsV1(root)).find(open=>open.group===id),group=find(),wish=readChangeWishV1(root,id);
 if(group===undefined){dropChangeWishV1(root,id);return;}
 const files=group.members.map(row=>row.path),minutes=(since:number):number=>Math.floor((now()-since)/60_000),tell=(key:ChangeWishTextV1,values:Readonly<Record<string,string|number>>={}):Promise<boolean>=>ports.tell(group.author,changeWishTextV1(key,{group:id,paths:files.join(", "),...values}));
 const noticed=async(sent:Promise<boolean>):Promise<void>=>{if(await sent)appendGroupEventV1(root,{event:"group-noticed",group:id,atMs:now()});};
 if(wish===undefined){await noticed(tell("forgotten",{minutes:minutes(group.openedMs)}));return;}
 if(JSON.stringify(changeContentsV1(root,files))!==JSON.stringify(wish.contents)){dropChangeWishV1(root,id);await noticed(tell("edited"));return;}
 const outcome=await ports.publish(wish.author,wish.language);
 if(find()===undefined){dropChangeWishV1(root,id);await tell("left");return;}
 const open=readChangeWishV1(root,id);
 if(open===undefined){await noticed(tell("stays",{lines:outcome.lines.join("\n")}));return;}
 if(!open.told&&now()-open.atMs>=GATE_POLICY_V1.deadlineMs&&await tell("waits",{minutes:minutes(open.atMs)}))writeChangeWishV1(root,id,{...open,told:true});
}

const RUNNER=join(import.meta.dir,"📜️script.ts");
/** ⏰️ All that stays running in the mode `asked`: a look at the group log once per window; a set that is due is looked at in a process of its own, one at a time. */
export async function runChangeWishesV1(root:string,signal:AbortSignal,say:(line:string)=>void,look:(group:string)=>Promise<void>=async group=>{
 const child=Bun.spawn([process.execPath,RUNNER],{cwd:root,stdin:new Blob([JSON.stringify({root,group})]),stdout:"ignore",stderr:"pipe",signal}),[error,code]=await Promise.all([new Response(child.stderr).text(),child.exited]);
 if(code!==0&&!signal.aborted)throw new Error(error.trim().slice(-300)||`exit ${code}`);
},windowMs:number=CHANGE_GROUP_POLICY_V1.guardWindowMilliseconds):Promise<void>{
 while(!signal.aborted&&guardModeV1(root)==="asked"){
  for(const group of changesDueV1(root)){if(signal.aborted)return;await look(group.group).catch(error=>{if(!signal.aborted)say(`${group.group}: ${(error as Error).message}`);});}
  if(signal.aborted)return;
  await new Promise<void>(done=>{const end=():void=>{clearTimeout(timer);signal.removeEventListener("abort",end);done();},timer=setTimeout(end,windowMs);signal.addEventListener("abort",end,{once:true});});
 }
}

