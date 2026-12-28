import {execFile,spawn} from "node:child_process";
import {mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {RemoteExecutionSidecarContextV1} from "../🧰️shared/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ☕️ The duty to keep this machine awake while its build agent runs: one holder process that ends by itself after a fixed time, found in the process table (never in a file), started when it is missing and replaced before its time is over. It outlives the agent and the replica service, so a restart of either leaves no gap. Two agents that overlap during a handover agree on the youngest holder.
 * @see ./🧬️schema/🔣️.json @see https://keith.github.io/xcode-man-pages/caffeinate.8.html */
export const AWAKE_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type AwakeStateV1="held"|"partial"|"unverified"|"missing"|"disabled"|"unsupported";
export type AwakeRecordV1=Readonly<{version:1;origin:string;atMs:number;sinceMs:number;state:AwakeStateV1;holder:number|null;lacking:readonly string[];starts:number;screenLocked:boolean|null}>;
export type AwakeProcessV1=Readonly<{pid:number;ageSeconds:number;command:string}>;
export type AwakePlanV1=Readonly<{keep:number|null;end:readonly number[];start:boolean}>;
export type AwakeViewV1=Readonly<{state:AwakeStateV1;holder:number|null;lacking:readonly string[];screenLocked:boolean|null}>;
/** 🔌️ What the duty needs of one operating system; `undefined` for a system without an implementation. */
export type AwakeHostV1=Readonly<{required:readonly string[];command:readonly string[];processes():Promise<readonly AwakeProcessV1[]>;start(command:readonly string[]):number|null;end(pid:number):void;assertions(holder:number):Promise<readonly string[]|null>;screenLocked():Promise<boolean|null>}>;

const recordValidator=compileJsonSchemaSubset({$ref:"#/definitions/Record"},schema);
export const awakeRecordErrorsV1=(value:unknown):readonly string[]=>recordValidator.validate(value);

/** 📋️ The rows of `ps -axo pid=,etime=,command=`; the age is `[[days-]hours:]minutes:seconds`. */
export function parseAwakeProcessesV1(text:string):readonly AwakeProcessV1[]{
 return text.split("\n").flatMap(line=>{const match=/^\s*(\d+)\s+(?:(?:(\d+)-)?(\d+):)?(\d+):(\d+)\s+(.*\S)\s*$/u.exec(line);return match===null?[]:[{pid:Number(match[1]),ageSeconds:((Number(match[2]??0)*24+Number(match[3]??0))*60+Number(match[4]))*60+Number(match[5]),command:match[6]!}];});
}

/** 🔎️ The assertion names that `pmset -g assertions` lists for one process, sorted and once each. */
export function parseAwakeAssertionsV1(text:string,pid:number):readonly string[]{
 return [...new Set([...text.matchAll(/^\s*pid (\d+)\([^)]*\): \[[^\]]*\] \S+ (\w+) named:/gmu)].filter(match=>Number(match[1])===pid).map(match=>match[2]!))].sort();
}

/** 🔒️ Whether the console is locked by the root entry of `ioreg`; `null` when it does not say. */
export function parseAwakeScreenV1(text:string):boolean|null{
 const match=/"IOConsoleLocked" = (Yes|No)/u.exec(text);return match===null?null:match[1]==="Yes";
}

/** 🧭️ What one round does: it keeps the youngest holder (of the same age the lowest process id) and ends the others. It starts one when there is none or when the kept one is due for renewal, which ends in the next round. Switched off, it ends every holder. */
export function planAwakeV1(input:Readonly<{processes:readonly AwakeProcessV1[];holder:string;enabled:boolean}>):AwakePlanV1{
 const holders=input.processes.filter(row=>row.command===input.holder).sort((left,right)=>left.ageSeconds-right.ageSeconds||left.pid-right.pid),pids=holders.map(row=>row.pid);
 return input.enabled?{keep:pids[0]??null,end:pids.slice(1),start:holders[0]===undefined||holders[0].ageSeconds>=AWAKE_POLICY_V1.renewSeconds}:{keep:null,end:pids,start:false};
}

/** ⚖️ The state of a machine from its holder and the assertions the system lists for it (`null`: not readable). */
export function judgeAwakeV1(holder:number|null,held:readonly string[]|null,required:readonly string[]):Readonly<{state:AwakeStateV1;lacking:readonly string[]}>{
 if(holder===null)return {state:"missing",lacking:required};
 if(held===null)return {state:"unverified",lacking:[]};
 const lacking=required.filter(name=>!held.includes(name));
 return {state:lacking.length===0?"held":"partial",lacking};
}

const text=(key:keyof typeof schema.definitions.Texts.const.en,values:Readonly<Record<string,string|number>>):string=>(["en","de"] as const).map(language=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""))).join(" / ");

/** 🔁️ One round: looks at the process table, corrects it by the plan and verifies the result with the system's own list of assertions. */
export async function awakeRoundV1(host:AwakeHostV1|undefined,input:Readonly<{enabled:boolean;settleMilliseconds?:number;say?:(line:string)=>void;started?:()=>void}>):Promise<AwakeViewV1>{
 const none={holder:null,lacking:[],screenLocked:null} as const;
 if(host===undefined)return {...none,state:input.enabled?"unsupported":"disabled"};
 const plan=planAwakeV1({processes:await host.processes(),holder:host.command.join(" "),enabled:input.enabled});
 for(const pid of plan.end){host.end(pid);input.say?.(text("ended",{holder:pid}));}
 const screenLocked=await host.screenLocked();
 if(!input.enabled)return {...none,state:"disabled",screenLocked};
 let holder=plan.keep;
 if(plan.start){
  const next=host.start(host.command);
  if(next!==null){holder=next;input.started?.();input.say?.(text("started",{holder}));await delay(input.settleMilliseconds??AWAKE_POLICY_V1.settleMilliseconds);}
 }
 return {...judgeAwakeV1(holder,holder===null?null:await host.assertions(holder),host.required),holder,screenLocked};
}

const run=(command:readonly string[]):Promise<string>=>new Promise((resolve,reject)=>{execFile(command[0]!,command.slice(1),{timeout:AWAKE_POLICY_V1.intervalMilliseconds,maxBuffer:33_554_432,encoding:"utf8"},(error,stdout)=>error?reject(error):resolve(stdout));});

/** 🖥️ The implementation for one operating system from the policy; `undefined` where it names none. */
export function systemAwakeHostV1(platform:NodeJS.Platform=process.platform):AwakeHostV1|undefined{
 const system=(AWAKE_POLICY_V1.platforms as Readonly<Record<string,typeof AWAKE_POLICY_V1.platforms.darwin|null>>)[platform];
 if(system===undefined||system===null)return undefined;
 return {
  required:system.required,
  command:system.holder,
  processes:async()=>parseAwakeProcessesV1(await run(system.processes)),
  start:command=>{const child=spawn(command[0]!,command.slice(1),{detached:true,stdio:"ignore"});child.once("error",()=>undefined);child.unref();return child.pid??null;},
  end:pid=>{try{process.kill(pid,"SIGTERM");}catch{}},
  assertions:holder=>run(system.assertions).then(answer=>parseAwakeAssertionsV1(answer,holder),()=>null),
  screenLocked:()=>run(system.screen).then(parseAwakeScreenV1,()=>null),
 };
}

/** 📖️ The record that the agent before this one left in the worktree; `undefined` without a valid one of this origin. */
async function previous(file:string,origin:string|undefined):Promise<AwakeRecordV1|undefined>{
 try{const value:unknown=JSON.parse(await readFile(file,"utf8"));return awakeRecordErrorsV1(value).length===0&&(value as AwakeRecordV1).origin===origin?value as AwakeRecordV1:undefined;}catch{return undefined;}
}

async function publish(file:string,record:AwakeRecordV1):Promise<void>{
 const stage=`${file}.${process.pid}.tmp`;
 try{await mkdir(dirname(file),{recursive:true});await writeFile(stage,JSON.stringify(record)+"\n");await rename(stage,file);}catch(error){await rm(stage,{force:true}).catch(()=>undefined);throw error;}
}

/** 🔂️ Runs the duty until the agent ends, also while it drains. The holder runs on by itself, so an agent or a service that restarts never lets the machine sleep; the next agent carries on the start of the state while the same holder runs. A failing round is said and tried again; it never ends the agent. */
export async function keepAwakeV1(context:RemoteExecutionSidecarContextV1,ports:Readonly<{host?:AwakeHostV1;intervalMilliseconds?:number;settleMilliseconds?:number}>={}):Promise<void>{
 const signal=context.signal,{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:origin}=context.environment;
 const host="host" in ports?ports.host:systemAwakeHostV1(),file=join(context.root,".cache","f",AWAKE_POLICY_V1.file),before=await previous(file,origin),enabled=context.environment[AWAKE_POLICY_V1.switch]!=="off";
 let last:AwakeRecordV1|undefined,said:AwakeStateV1|undefined,publishedMs=-Infinity,starts=0;
 while(!signal.aborted){
  try{
   const view=await awakeRoundV1(host,{enabled,settleMilliseconds:ports.settleMilliseconds,say:context.write,started:()=>{starts++;}}),atMs=Date.now();
   if(view.state!==said){said=view.state;context.write(text("state",{state:said}));}
   if(origin!==undefined){
    const changed=last===undefined||view.state!==last.state||view.holder!==last.holder||view.screenLocked!==last.screenLocked,record:AwakeRecordV1={version:1,origin,atMs,sinceMs:last===undefined?before!==undefined&&view.state===before.state&&view.holder===before.holder&&atMs-before.atMs<=AWAKE_POLICY_V1.staleSeconds*1000?before.sinceMs:atMs:view.state===last.state?last.sinceMs:atMs,...view,starts},errors=awakeRecordErrorsV1(record);
    if(errors.length>0)throw Error(errors.slice(0,3).join("; "));
    last=record;
    if(changed||atMs-publishedMs>=AWAKE_POLICY_V1.publishMilliseconds){
     await publish(file,record);
     if(store!==undefined&&store!==""&&await storeGateV1.settle(store)==="ok"){await publish(join(store,"v1","origins",origin,AWAKE_POLICY_V1.file),record);publishedMs=atMs;}
    }
   }
  }catch(error){context.write(text("failed",{reason:error instanceof Error?error.message:String(error)}));}
  await delay(ports.intervalMilliseconds??AWAKE_POLICY_V1.intervalMilliseconds,undefined,{signal}).catch(()=>undefined);
 }
}
