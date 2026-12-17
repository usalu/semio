import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {resolveWorkerNameV1} from "../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const policy=schema.policy,messages=schema.messages;

/** 🩺️ What the store says about one worker: the retirement record, the readiness record (as the sidecar writes it), the memory guard and whether the machine has a fleet registration. */
export type FleetBlockerEvidenceV1=Readonly<{origin:string;nowMs:number;retired:Readonly<{retired:boolean;probationUntilMs:number|null}>|null;credential:boolean;memory:Readonly<{hold:boolean;level:string;availableMegabytes:number}>|null;ready:Readonly<{ready:boolean;stage:string|null;stageIndex:number;stageCount:number;refusal:string|null;reasonCode:string|null;fault:string|null;lastFault:string|null;lastCode:string|null;consentBlocked:boolean}>|null}>;
export type FleetBlockerKindV1="retired"|"probation"|"credential"|"no-record"|"refusal"|"disk"|"memory"|"stage"|"ready";
export type FleetBlockerV1=Readonly<{origin:string;kind:FleetBlockerKindV1;en:string;de:string}>;

const cut=(text:string):string=>text.length<=policy.maximumDetailCharacters?text:text.slice(0,policy.maximumDetailCharacters);

function decide(evidence:FleetBlockerEvidenceV1):Readonly<{kind:FleetBlockerKindV1;detail:string}>{
 const {retired,ready,memory}=evidence;
 if(retired?.retired===true)return{kind:"retired",detail:""};
 if(retired?.probationUntilMs!=null&&retired.probationUntilMs>evidence.nowMs)return{kind:"probation",detail:""};
 if(!evidence.credential)return{kind:"credential",detail:"@detail-registration"};
 if(ready===null)return{kind:"no-record",detail:""};
 if(ready.consentBlocked)return{kind:"credential",detail:"@detail-consent"};
 if(ready.refusal!==null&&ready.refusal!=="")return{kind:"refusal",detail:ready.refusal};
 if(ready.ready)return{kind:"ready",detail:""};
 const text=ready.fault??ready.lastFault??"";
 if(new RegExp(policy.diskPattern,"iu").test(text))return{kind:"disk",detail:cut(text)};
 if((memory?.hold===true&&policy.memoryLevels.includes(memory.level))||(ready.lastCode!==null&&policy.memoryCodes.includes(ready.lastCode))||(ready.reasonCode!==null&&policy.memoryCodes.includes(ready.reasonCode)))return{kind:"memory",detail:cut(text)||(memory===null?"":`${memory.level}, ${memory.availableMegabytes} MB free`)};
 return{kind:"stage",detail:cut(text)};
}

/** 🩺️ The first blocker of one worker, in English and German: retired, probation, credential, no record, refusal, disk, memory, stage, else ready; a pure function.
 * @see ./🧪️cases.json @see ./🐍️.py */
export function fleetBlockerV1(evidence:FleetBlockerEvidenceV1):FleetBlockerV1{
 const {kind,detail}=decide(evidence),ready=evidence.ready;
 const say=(language:"en"|"de"):string=>{
  const table=messages[language] as Readonly<Record<string,string>>,key=kind==="stage"&&detail===""?"stage-plain":kind;
  const fields:Record<string,string>={origin:evidence.origin,detail:detail.startsWith("@")?table[detail.slice(1)]!:detail,minutes:String(kind==="probation"?Math.ceil((evidence.retired!.probationUntilMs!-evidence.nowMs)/60000):0),stage:ready?.stage??"",index:kind==="stage"?String(ready?.stageIndex??0):"",count:String(ready?.stageCount??"")};
  return table[key]!.replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");
 };
 return{origin:evidence.origin,kind,en:say("en"),de:say("de")};
}

const read=(path:string):Record<string,any>|null=>{try{return JSON.parse(readFileSync(path,"utf8")) as Record<string,any>;}catch{return null;}};

type FleetBlockerQueryV1=Readonly<{storeRoot:string;nowMs:number;worker?:string}>;

/** 📖️ Reads each selected worker's first blocker with both translations, sorted by origin. A unique short name selects one worker. */
export function readFleetBlockersV1(input:FleetBlockerQueryV1):readonly FleetBlockerV1[]{
 const directory=join(input.storeRoot,"v1","origins");
 let known:string[];
 try{known=readdirSync(directory).sort();}catch{return[];}
 const named=input.worker===undefined?undefined:resolveWorkerNameV1(input.worker,known);
 if(input.worker!==undefined&&named===null)return[];
 return known.filter(origin=>named===undefined||origin===named).map(origin=>{
  const folder=join(directory,origin),retired=read(join(folder,"retired.json")),ready=read(join(folder,"ready.json")),memory=read(join(folder,"memory.json"));
  return fleetBlockerV1({origin,nowMs:input.nowMs,credential:read(join(folder,"fleet-auth.json"))!==null,
   retired:retired===null?null:{retired:retired.retired===true,probationUntilMs:Number.isFinite(retired.probation?.untilMs)?retired.probation.untilMs:null},
   memory:memory===null?null:{hold:memory.hold===true,level:String(memory.level??""),availableMegabytes:Number(memory.host?.availableMegabytes??0)},
   ready:ready===null?null:{ready:ready.ready===true,stage:ready.stage??null,stageIndex:Number(ready.stageIndex??0),stageCount:Number(ready.stageCount??0),refusal:typeof ready.refusal==="string"?ready.refusal:null,reasonCode:ready.reason?.code??null,fault:ready.fault??null,lastFault:ready.lastFailure?.fault??null,lastCode:ready.lastFailure?.code??null,consentBlocked:ready.consentBlocked!==null&&ready.consentBlocked!==undefined&&ready.consentBlocked!==false}});
 });
}

/** 🪧️ Projects the store's blockers to the requested language for text readers. */
export function fleetWhyNotReadyV1(input:FleetBlockerQueryV1&Readonly<{language:"en"|"de"}>):readonly Readonly<{origin:string;kind:FleetBlockerKindV1;text:string}>[]{
 return readFleetBlockersV1(input).map(row=>({origin:row.origin,kind:row.kind,text:row[input.language]}));
}
