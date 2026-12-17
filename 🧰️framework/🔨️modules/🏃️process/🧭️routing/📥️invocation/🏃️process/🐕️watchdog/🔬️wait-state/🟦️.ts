import{execFile}from"node:child_process";
import{readFileSync}from"node:fs";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
const limits=Object.freeze({...schema.definitions.Policy.const.waitState});
/** 🔌️ What the observation reads: the platform, a file read and a bounded command run, so every platform's reading is checked against recorded output. */
export type ScriptProcessWaitStatePortsV1=Readonly<{platform:NodeJS.Platform;read:(path:string)=>string|undefined;run:(command:string,args:readonly string[],timeoutMilliseconds:number)=>Promise<string|undefined>}>;
/** 🔬️ What one silent child waits for. @see ../🧬️schema/🔣️.json (`WaitState`) */
export type ScriptProcessWaitStateV1=Readonly<{version:1;pid:number;platform:string;state:string|null;wchan:string|null;syscall:string|null;stack:readonly string[];sample:readonly string[];priority:number|null;cpuSeconds:number|null;ageSeconds:number|null;starved:boolean}>;
const realPortsV1:ScriptProcessWaitStatePortsV1=Object.freeze({platform:process.platform,read:path=>{try{return readFileSync(path,"utf8");}catch{return undefined;}},run:(command,args,timeoutMilliseconds)=>new Promise(done=>{try{execFile(command,[...args],{timeout:timeoutMilliseconds,maxBuffer:4194304,encoding:"utf8",windowsHide:true},(error,stdout)=>done(error&&!stdout?undefined:stdout));}catch{done(undefined);}})});
const clip=(line:string):string=>line.trimEnd().slice(0,limits.maximumLineCharacters),lines=(text:string|undefined):string[]=>(text??"").split("\n").map(clip).filter(line=>line.trim().length>0).slice(0,limits.maximumLines);
/** 🕰️ Seconds of a `ps` clock (`[[dd-]hh:]mm:ss[.ff]`), null when it is none. */
export function psClockSecondsV1(text:string|undefined):number|null{
 const found=/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)$/u.exec(text??"");
 return found===null?null:Number(found[1]??0)*86400+Number(found[2]??0)*3600+Number(found[3])*60+Number(found[4]);
}
/** 🥵️ Whether a process waits for the scheduler: runnable (`R`), at or below the background priority band, older than the minimum age and with a CPU share below the declared bound. @see ../🧬️schema/🔣️.json (`WaitState.starved`) */
export function scriptProcessStarvedV1(state:string|null,priority:number|null,cpuSeconds:number|null,ageSeconds:number|null):boolean{
 const rule=limits.starved;
 return state?.startsWith("R")===true&&priority!==null&&priority<=rule.priorityAtMost&&cpuSeconds!==null&&ageSeconds!==null&&ageSeconds>=rule.minimumAgeSeconds&&cpuSeconds<ageSeconds*rule.cpuShareBelow;
}
const nothing=(text:string|undefined):string|null=>{const value=text?.trim();return value===undefined||value===""||value==="0"||value==="-"?null:value;};
/** 🔭️ Reads the wait state of one process without disturbing it: Linux `/proc/<pid>/{status,wchan,syscall,stack}` where readable, macOS `ps` state and wait channel plus the top of the `sample` call graph; a reading the platform or the permissions refuse is null or empty, never an error. */
export async function scriptProcessWaitStateV1(pid:number,ports:ScriptProcessWaitStatePortsV1=realPortsV1):Promise<ScriptProcessWaitStateV1>{
 let state:string|null=null,wchan:string|null=null,syscall:string|null=null,stack:string[]=[],sample:string[]=[],priority:number|null=null,cpuSeconds:number|null=null,ageSeconds:number|null=null;
 if(ports.platform==="linux"){
  const status=ports.read(`/proc/${pid}/status`),found=/^State:\s*(.+)$/mu.exec(status??""),call=nothing(ports.read(`/proc/${pid}/syscall`)?.split(/\s+/u)[0]);
  state=found?.[1]?.trim()??null;wchan=nothing(ports.read(`/proc/${pid}/wchan`));syscall=call===null||call==="running"?null:call;stack=lines(ports.read(`/proc/${pid}/stack`));
 }else if(ports.platform==="darwin"){
  const row=(await ports.run("ps",["-o","stat=,wchan=,pri=,time=,etime=,comm=","-p",String(pid)],limits.commandTimeoutMilliseconds))?.trim().split(/\s+/u)??[];
  state=nothing(row[0]);wchan=nothing(row[1]);priority=Number.isInteger(Number(row[2]))&&row[2]!==undefined?Number(row[2]):null;cpuSeconds=psClockSecondsV1(row[3]);ageSeconds=psClockSecondsV1(row[4]);
  const graph=await ports.run("sample",[String(pid),String(limits.sampleSeconds)],limits.commandTimeoutMilliseconds),at=(graph??"").indexOf("Call graph:");
  if(graph!==undefined&&at>=0)sample=lines(graph.slice(at+"Call graph:".length));
 }
 return Object.freeze({version:1,pid,platform:ports.platform,state,wchan,syscall,stack:Object.freeze(stack),sample:Object.freeze(sample),priority,cpuSeconds,ageSeconds,starved:scriptProcessStarvedV1(state,priority,cpuSeconds,ageSeconds)});
}
/** 🌐️ The bilingual notice of a child that is starved by its scheduler priority, empty when none is. */
export function scriptProcessStarvedNoticeV1(states:readonly ScriptProcessWaitStateV1[],languages:readonly("en"|"de")[]):string{
 return states.filter(state=>state.starved).map(state=>languages.map(language=>schema.definitions.Notice.const.starved[language].replace("{pid}",String(state.pid)).replace("{priority}",String(state.priority)).replace("{cpuSeconds}",String(Math.round(state.cpuSeconds??0))).replace("{ageSeconds}",String(Math.round(state.ageSeconds??0)))).join(" / ")).join("\n");
}
/** 🔭️ The readings of the first children of a quiet process, side by side. */
export const scriptProcessWaitStatesV1=(children:readonly number[],ports:ScriptProcessWaitStatePortsV1=realPortsV1):Promise<readonly ScriptProcessWaitStateV1[]>=>Promise.all(children.slice(0,limits.maximumChildren).map(pid=>scriptProcessWaitStateV1(pid,ports)));
/** 🧾️ The run-record lines of the first children of a quiet process, one machine record per line behind the prefix every watchdog line carries (so they are no progress); the readings run side by side. */
export const scriptProcessWaitStateRecordV1Of=(states:readonly ScriptProcessWaitStateV1[]):string=>states.map(state=>limits.recordPrefix+JSON.stringify(state)+"\n").join("");
/** 🧾️ The record of the first children, read now. */
export async function scriptProcessWaitStateRecordV1(children:readonly number[],ports:ScriptProcessWaitStatePortsV1=realPortsV1):Promise<string>{return scriptProcessWaitStateRecordV1Of(await scriptProcessWaitStatesV1(children,ports));}
