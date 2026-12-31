/** ⌨️ `drain set|open|lend|show|clear`: the one writer of the drain marks, run on the hub through the remote-execution entry (`🏃️entry`).
 * @see ../🟦️.ts, ../🧪️tests/🟦️.ts */
import {randomBytes} from "node:crypto";
import {existsSync,mkdirSync,readdirSync,renameSync,writeFileSync} from "node:fs";
import {userInfo} from "node:os";
import {dirname,join} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {remoteCacheLanguagesV1} from "../../../../🌐️remote-cache/⌨️command/🟦️.ts";
import {readFleetMachineV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import loadSchema from "../../../🌡️load/🧬️schema/🔣️.json" with {type:"json"};
import {readSchedulerJournalV1} from "../../📓️journal/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {SCHEDULER_DRAIN_PASS_V1,schedulerDrainPassBothV1,schedulerDrainPassDigestV1,schedulerDrainPassFolderV1,schedulerDrainPassMarkV1,schedulerDrainPassOfMarkV1,schedulerDrainPassReadV1,schedulerDrainPassTextV1} from "../🎟️pass/🟦️.ts";
import {readSchedulerDrainsV1,SCHEDULER_DRAIN_POLICY_V1,schedulerDrainBothV1,schedulerDrainPathV1,schedulerClassOfMarkV1,schedulerDrainProblemV1,schedulerDrainTextV1,schedulerDrainTimeV1,schedulerOpenedClassV1,schedulerOpeningOfMarkV1,SCHEDULER_DRAIN_LEND_V1,schedulerLendMarkV1,schedulerLendOfMarkV1,type SchedulerDrainV1} from "../🟦️.ts";

/** ✍️ Changes the marks under the one writer lock and replaces the file with an atomic rename; rows past their end are dropped. */
function changeSchedulerDrainsV1(path:string,nowMs:number,change:(rows:readonly SchedulerDrainV1[])=>readonly SchedulerDrainV1[]):Readonly<{replaced:boolean}>{
 mkdirSync(dirname(path),{recursive:true});
 const writer=preparePersistentPhysicalLockV1(`${path}.lock`);
 try{
  if(!writer.tryLock("exclusive"))throw Error(schedulerDrainBothV1("busy"));
  const read=readSchedulerDrainsV1(path),file={version:1,rows:change(read.rows.filter(row=>row.untilMs>nowMs))},problem=schedulerDrainProblemV1(file),next=`${path}.${process.pid}.tmp`;
  if(problem!==undefined)throw Error(schedulerDrainBothV1("invalid",{problem}));
  writeFileSync(next,`${JSON.stringify(file,null,1)}\n`);renameSync(next,path);
  return {replaced:read.problem!==undefined};
 }finally{writer.close();}
}

/** 🎛️ What the drain command needs of its host; `path`, `machine`, `now` and `random` (the bytes of a pass token) are injectable for tests. */
export type SchedulerDrainCommandContextV1=Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;write:(line:string)=>void;path?:string;machine?:()=>Readonly<{originId:string;storeRoot?:string}>|undefined;now?:()=>number;random?:()=>Uint8Array}>;

/** 📇️ The machines the fleet store of the hub knows (one folder each under `v1/origins`), registered at the scheduler or not; `undefined` when the list cannot be read or names nobody. Local files only. */
function knownOriginsV1(storeRoot:string|undefined):readonly string[]|undefined{
 if(storeRoot===undefined)return undefined;
 try{const names=readdirSync(join(storeRoot,"v1","origins"),{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name).sort();return names.length>0?names:undefined;}catch{return undefined;}
}

/** 📏️ Whether two names differ by at most two inserted, removed or replaced characters. */
function closeV1(left:string,right:string):boolean{
 let row=Array.from({length:right.length+1},(_,index)=>index);
 for(let i=1;i<=left.length;i++){const next=[i];for(let j=1;j<=right.length;j++)next.push(Math.min(row[j]!+1,next[j-1]!+1,row[j-1]!+(left[i-1]===right[j-1]?0:1)));row=next;}
 return row[right.length]!<=2;
}

/** 🧭️ The known names a mistyped one may mean: those that hold it, are held by it or are close to it, else all of them. */
const nearOriginsV1=(name:string,known:readonly string[]):readonly string[]=>{const near=known.filter(other=>other.includes(name)||name.includes(other)||closeV1(name,other));return (near.length>0?near:known).slice(0,12);};

const UNITS_V1={m:60_000,h:3_600_000,d:86_400_000} as const;

/** 🎬️ `drain set|open|lend|pass|show|clear`; `args` are the words after `drain`. All but `show` run on the hub only. */
export function runSchedulerDrainCommandV1(args:readonly string[],context:SchedulerDrainCommandContextV1):Readonly<{exitCode:number;result:Readonly<{version:1;rows:readonly SchedulerDrainV1[]}>}>{
 const [operation,...rest]=args,flags=new Map<string,string>(),words:string[]=[];
 for(let index=0;index<rest.length;index++){
  const word=rest[index]!;
  if(!word.startsWith("--")){words.push(word);continue;}
  const cut=word.indexOf("="),name=cut<0?word:word.slice(0,cut),value=cut<0?rest[++index]:word.slice(cut+1);
  if(!["--reason","--for","--until","--by","--only","--language"].includes(name)||flags.has(name)||value===undefined||value==="")throw Error(schedulerDrainBothV1("syntax"));
  flags.set(name,value);
 }
 const languages=remoteCacheLanguagesV1(flags.get("--language"),context.environment),path=context.path??schedulerDrainPathV1(context.root),now=(context.now??Date.now)();
 const say=(key:keyof typeof schema.texts,variables:Readonly<Record<string,string|number>>={}):void=>{for(const language of languages)context.write(schedulerDrainTextV1(language,key,variables));};
 const hub=():Readonly<{originId:string;storeRoot?:string}>=>{const machine=(context.machine??(()=>readFleetMachineV1(context.root)))();if(machine===undefined||!machine.originId.endsWith(loadSchema.definitions.Policy.const.coordinatorOriginSuffix))throw Error(schedulerDrainBothV1("notHub",{origin:machine?.originId??"?"}));return machine;};
 const classes=flags.get("--only")?.split(","),closed=SCHEDULER_DRAIN_POLICY_V1.classes as readonly string[];
 if(operation==="pass"){
  const reason=flags.get("--reason"),span=/^([0-9]{1,3})m$/u.exec(flags.get("--for")??""),origin=words[0]??"";
  if(words.length!==1||reason===undefined||!flags.has("--for")||flags.has("--until")||classes!==undefined)throw Error(schedulerDrainPassBothV1("syntax"));
  const minutes=span===null?0:Number(span[1]);
  if(minutes<1||minutes*60>SCHEDULER_DRAIN_PASS_V1.maximumSeconds)throw Error(schedulerDrainPassBothV1("span",{minutes:SCHEDULER_DRAIN_PASS_V1.maximumSeconds/60}));
  hub();
  const token=Buffer.from((context.random??(()=>randomBytes(SCHEDULER_DRAIN_PASS_V1.tokenBytes)))()).toString("hex"),name=schedulerDrainPassMarkV1(origin,schedulerDrainPassDigestV1(token));
  const setBy=flags.get("--by")??(userInfo().username.replace(/[^A-Za-z0-9._@-]+/gu,"-").slice(0,64)||"operator");
  let untilMs=now;
  changeSchedulerDrainsV1(path,now,rows=>{
   const mark=rows.find(row=>row.origin===origin&&schedulerClassOfMarkV1(origin)===undefined&&schedulerOpeningOfMarkV1(origin)===undefined&&schedulerDrainPassOfMarkV1(origin)===undefined);
   if(mark===undefined)throw Error(schedulerDrainPassBothV1("loose",{origin}));
   if(!schedulerDrainPassReadV1(path,origin))throw Error(schedulerDrainPassBothV1("unread",{origin}));
   untilMs=Math.min(now+minutes*UNITS_V1.m,mark.untilMs);
   return [...rows.filter(row=>schedulerDrainPassOfMarkV1(row.origin)?.origin!==origin),{origin:name,reason,setBy,setAtMs:now,untilMs}];
  });
  for(const language of languages)context.write(schedulerDrainPassTextV1(language,"set",{origin,until:schedulerDrainTimeV1(untilMs),by:setBy,reason,variable:SCHEDULER_DRAIN_PASS_V1.environment}));
  context.write(token);
  return {exitCode:0,result:{version:1,rows:readSchedulerDrainsV1(path).rows.filter(row=>row.untilMs>now)}};
 }
 if(classes!==undefined&&(words.length!==1||operation==="show"||operation==="set"&&words[0]!=="all"||operation==="open"&&words[0]==="all"||classes.some((klass,at)=>!closed.includes(klass)||classes.indexOf(klass)!==at)))throw Error(schedulerDrainBothV1("only",{classes:closed.join(", ")}));
 if((operation==="set"||operation==="open"&&classes!==undefined)&&words.length===1){
  const reason=flags.get("--reason"),span=flags.get("--for"),until=flags.get("--until");
  if(reason===undefined||(span===undefined)===(until===undefined))throw Error(schedulerDrainBothV1("syntax"));
  const match=span===undefined?null:/^([0-9]{1,6})([mhd])$/u.exec(span),untilMs=span===undefined?Date.parse(until!):match===null?NaN:now+Number(match[1])*UNITS_V1[match[2] as keyof typeof UNITS_V1];
  if(!Number.isSafeInteger(untilMs)||untilMs<=now||untilMs-now>SCHEDULER_DRAIN_POLICY_V1.maximumSeconds*1000)throw Error(schedulerDrainBothV1("end",{days:SCHEDULER_DRAIN_POLICY_V1.maximumSeconds/86_400}));
  const setBy=flags.get("--by")??(userInfo().username.replace(/[^A-Za-z0-9._@-]+/gu,"-").slice(0,64)||"operator");
  const checked=(origin:string,machine:Readonly<{storeRoot?:string}>):boolean=>{const known=knownOriginsV1(context.environment.SEMIO_FLEET_STORE_ROOT||machine.storeRoot);if(known!==undefined&&!known.includes(origin))throw Error(schedulerDrainBothV1("unknown",{origin,near:nearOriginsV1(origin,known).join(", ")}));return known!==undefined;};
  if(classes!==undefined&&operation==="open"){
   const origin=words[0]!,sure=checked(origin,hub()),marks=classes.map((klass):SchedulerDrainV1=>({origin:schedulerOpenedClassV1(klass,origin)!,reason,setBy,setAtMs:now,untilMs})),names=new Set(marks.map(mark=>mark.origin));
   if(changeSchedulerDrainsV1(path,now,rows=>{const loose=classes.filter(klass=>!rows.some(row=>schedulerClassOfMarkV1(row.origin)===klass));if(loose.length>0)throw Error(schedulerDrainBothV1("openLoose",{classes:loose.join(", ")}));return [...rows.filter(other=>!names.has(other.origin)),...marks];}).replaced)say("replaced");
   for(const klass of classes)say("openSet",{klass,origin,until:schedulerDrainTimeV1(untilMs),by:setBy,reason});
   if(!sure)say("unchecked",{origin});
   return {exitCode:0,result:{version:1,rows:readSchedulerDrainsV1(path).rows.filter(row=>row.untilMs>now)}};
  }
  if(classes!==undefined){
   hub();const marks=classes.map((klass):SchedulerDrainV1=>({origin:SCHEDULER_DRAIN_POLICY_V1.classPrefix+klass,reason,setBy,setAtMs:now,untilMs})),names=new Set(marks.map(mark=>mark.origin));
   if(changeSchedulerDrainsV1(path,now,rows=>[...rows.filter(other=>!names.has(other.origin)),...marks]).replaced)say("replaced");
   for(const klass of classes)say("heldSet",{klass,until:schedulerDrainTimeV1(untilMs),by:setBy,reason});
   return {exitCode:0,result:{version:1,rows:readSchedulerDrainsV1(path).rows.filter(row=>row.untilMs>now)}};
  }
  const origin=words[0]!,sure=checked(origin,hub());
  const row:SchedulerDrainV1={origin:words[0]!,reason,setBy,setAtMs:now,untilMs};
  if(changeSchedulerDrainsV1(path,now,rows=>[...rows.filter(other=>other.origin!==row.origin&&other.origin!==schedulerLendMarkV1(row.origin)),row]).replaced)say("replaced");
  say("set",{origin:row.origin,until:schedulerDrainTimeV1(untilMs),by:row.setBy,reason});
  if(!sure)say("unchecked",{origin});
  const count=readSchedulerJournalV1(join(dirname(path),"build-scheduler.operations.json"),now,SCHEDULER_DRAIN_POLICY_V1.maximumSeconds*1000).filter(other=>other.stage==="EXECUTING"&&other.worker?.origin===origin).length;
  if(count>0)say("running",{origin,count});
 }else if(operation==="lend"&&words.length===1&&[...flags.keys()].every(flag=>flag==="--for"||flag==="--by"||flag==="--reason"||flag==="--language")){
  const span=/^([0-9]{1,6})([mhd])$/u.exec(flags.get("--for")??""),length=span===null?NaN:Number(span[1])*UNITS_V1[span[2] as keyof typeof UNITS_V1];
  if(!(length>0&&length<=SCHEDULER_DRAIN_LEND_V1.maximumSeconds*1000))throw Error(schedulerDrainBothV1("lendSpan",{minutes:SCHEDULER_DRAIN_LEND_V1.maximumSeconds/60}));
  hub();
  const origin=words[0]!,setBy=flags.get("--by")??(userInfo().username.replace(/[^A-Za-z0-9._@-]+/gu,"-").slice(0,64)||"operator");
  let lent=undefined as SchedulerDrainV1|undefined;
  if(changeSchedulerDrainsV1(path,now,rows=>{
   const mark=rows.find(row=>row.origin===origin&&schedulerClassOfMarkV1(origin)===undefined&&schedulerOpeningOfMarkV1(origin)===undefined&&schedulerLendOfMarkV1(origin)===undefined);
   if(mark===undefined)throw Error(schedulerDrainBothV1("lendLoose",{origin}));
   lent={origin:schedulerLendMarkV1(origin),reason:flags.get("--reason")??mark.reason,setBy,setAtMs:now,untilMs:Math.min(now+length,mark.untilMs)};
   return [...rows.filter(other=>other.origin!==lent!.origin),lent];
  }).replaced)say("replaced");
  say("lentSet",{origin,until:schedulerDrainTimeV1(lent!.untilMs),by:setBy,reason:lent!.reason});
 }else if(operation==="clear"&&words.length===1&&[...flags.keys()].every(flag=>flag==="--language"||flag==="--only")){
  hub();
  const target=words[0]!,taken:string[]=[];
  changeSchedulerDrainsV1(path,now,rows=>rows.filter(row=>{const klass=schedulerClassOfMarkV1(row.origin),part=schedulerOpeningOfMarkV1(row.origin),lend=schedulerLendOfMarkV1(row.origin),hit=classes!==undefined?classes.includes(klass??part?.klass??"")&&(target==="all"||part?.origin===target):target==="all"?klass===undefined&&part===undefined:row.origin===target||lend===target;if(hit)taken.push(klass??(part===undefined?row.origin:`${part.klass} (${part.origin})`));return !hit;}));
  if(taken.length>0)say("cleared",{origins:taken.join(", ")});else if(target==="all"&&classes===undefined)say("none");else say("nothing",{origin:classes?.join(", ")??target});
 }else if(operation==="show"&&words.length===0){
  const read=readSchedulerDrainsV1(path),rows=read.rows.filter(row=>row.untilMs>now);
  if(read.problem!==undefined)say("damaged",{path,problem:read.problem});
  if(rows.length===0)say("none");
  for(const row of rows){
   const pass=schedulerDrainPassOfMarkV1(row.origin);
   if(pass!==undefined){const used=existsSync(join(schedulerDrainPassFolderV1(path),pass.digest));for(const language of languages)context.write(schedulerDrainPassTextV1(language,"row",{origin:pass.origin,until:schedulerDrainTimeV1(row.untilMs),by:row.setBy,at:schedulerDrainTimeV1(row.setAtMs),reason:row.reason,used:used?schedulerDrainPassTextV1(language,"used"):""}));continue;}
   const part=schedulerOpeningOfMarkV1(row.origin),lend=schedulerLendOfMarkV1(row.origin);say(lend!==undefined?"lentRow":part!==undefined?"openRow":schedulerClassOfMarkV1(row.origin)===undefined?"row":"heldRow",{origin:lend??part?.origin??row.origin,klass:part?.klass??schedulerClassOfMarkV1(row.origin)??"",until:schedulerDrainTimeV1(row.untilMs),by:row.setBy,at:schedulerDrainTimeV1(row.setAtMs),reason:row.reason});}
 }else throw Error(schedulerDrainBothV1("syntax"));
 return {exitCode:0,result:{version:1,rows:readSchedulerDrainsV1(path).rows.filter(row=>row.untilMs>now)}};
}
