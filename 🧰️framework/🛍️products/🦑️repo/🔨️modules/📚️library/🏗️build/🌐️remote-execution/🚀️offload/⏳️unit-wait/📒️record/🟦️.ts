import {appendFileSync,mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {offloadCountersDirectoryV1} from "../../📊️counters/🟦️.ts";
import {UNIT_WAIT_FOR_WORKER_V1} from "../🟦️.ts";

/** 📒️ How the wait of one unit ended: on a worker or at home, after how long, with which limit, what the unit takes at home by its last record and what the way over the worker took in all; `reason` says why it came home. */
export type UnitWaitRecordV1=Readonly<{atMs:number;crate:string;way:"worker"|"home";waitedMs:number;limitMs:number;homeMs?:number;workerMs?:number;reason?:string}>;

/** 🧮️ The waits of one day and one way: how many ended within each bucket (`UNIT_WAIT_FOR_WORKER_V1.record.bucketSeconds`, the last field counts the longer ones), and the sums in milliseconds; `homeMs` counts only the `measured` units with a record. */
export type UnitWaitSumV1=Readonly<{count:number;buckets:readonly number[];waitedMs:number;measured:number;homeMs:number;workerMs:number;reasons:Readonly<Record<string,number>>}>;
export type UnitWaitDayV1=Readonly<{day:string;worker:UnitWaitSumV1;home:UnitWaitSumV1;full:boolean}>;

const policy=UNIT_WAIT_FOR_WORKER_V1.record,NAME=/^\d{4}-\d{2}-\d{2}\.jsonl$/u,directory=(workspace:string):string=>join(offloadCountersDirectoryV1(workspace),"waits"),dayOf=(atMs:number):string=>new Date(atMs).toISOString().slice(0,10);

/** 🖊️ Appends one record to the file of its day; a full day takes no more, and a new day removes the days beyond the kept ones. Never throws. */
export function recordUnitWaitV1(workspace:string,record:UnitWaitRecordV1):void{
 try{
  const folder=directory(workspace),file=join(folder,dayOf(record.atMs)+".jsonl");let size:number|undefined;
  try{size=statSync(file).size;}catch{}
  if(size===undefined){mkdirSync(folder,{recursive:true});for(const old of readdirSync(folder).filter(name=>NAME.test(name)).sort().slice(0,-(policy.days-1)))rmSync(join(folder,old),{force:true});}
  const line=JSON.stringify({...record,crate:record.crate.slice(0,80),...record.reason===undefined?{}:{reason:record.reason.slice(0,40)}})+"\n";
  if((size??0)+line.length<=policy.maximumBytes)appendFileSync(file,line);
 }catch{}
}

/** 🧮️ Folds the lines of one day; a torn line is left out. Pure.
 * @see ../🧪️tests/🐍️.py */
export function foldUnitWaitsV1(day:string,text:string):UnitWaitDayV1{
 const sums={worker:{count:0,buckets:policy.bucketSeconds.map(()=>0).concat(0),waitedMs:0,measured:0,homeMs:0,workerMs:0,reasons:{} as Record<string,number>},home:{count:0,buckets:policy.bucketSeconds.map(()=>0).concat(0),waitedMs:0,measured:0,homeMs:0,workerMs:0,reasons:{} as Record<string,number>}};
 for(const line of text.split("\n")){
  let row:UnitWaitRecordV1;try{row=JSON.parse(line) as UnitWaitRecordV1;}catch{continue;}
  const sum=sums[row.way];if(sum===undefined||!Number.isFinite(row.waitedMs))continue;
  const at=policy.bucketSeconds.findIndex(seconds=>row.waitedMs<seconds*1000);
  sum.count++;sum.buckets[at<0?policy.bucketSeconds.length:at]!++;sum.waitedMs+=row.waitedMs;if(row.homeMs!==undefined){sum.measured++;sum.homeMs+=row.homeMs;}sum.workerMs+=row.workerMs??0;if(row.reason!==undefined)sum.reasons[row.reason]=(sum.reasons[row.reason]??0)+1;
 }
 return{day,...sums,full:text.length>policy.maximumBytes-400};
}

/** 📤️ Writes the folded days of this machine to `unit-waits.json` of its own folder in the fleet store, whole or not at all. */
export function publishUnitWaitsV1(input:Readonly<{workspace:string;store:string;origin:string;now?:()=>number}>):boolean{
 const folder=directory(input.workspace),file=join(input.store,"v1","origins",input.origin,"unit-waits.json"),temporary=`${file}.${process.pid}.tmp`;
 let names:string[];try{names=readdirSync(folder).filter(name=>NAME.test(name)).sort().slice(-policy.days);}catch{return false;}
 try{statSync(dirname(file));writeFileSync(temporary,JSON.stringify({version:1,atMs:(input.now??Date.now)(),bucketSeconds:policy.bucketSeconds,days:names.map(name=>foldUnitWaitsV1(name.slice(0,10),readFileSync(join(folder,name),"utf8")))})+"\n");renameSync(temporary,file);return true;}
 catch{try{rmSync(temporary,{force:true});}catch{}return false;}
}

/** ⏲️ Publishes the folded days now and then until `signal` ends it, and only while the store is `open`. */
export function startUnitWaitReportV1(input:Readonly<{workspace:string;store:string;origin:string;open:()=>boolean;signal:AbortSignal}>):void{
 const publish=():void=>{try{if(input.open())publishUnitWaitsV1(input);}catch{}},timer=setInterval(publish,policy.publishMilliseconds);
 timer.unref?.();input.signal.addEventListener("abort",()=>clearInterval(timer),{once:true});publish();
}
