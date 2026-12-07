import {mkdirSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {readFile,readdir,stat} from "node:fs/promises";
import {tmpdir} from "node:os";
import {homedir} from "node:os";
import {join} from "node:path";
import {hostCapacityDirectoryV1} from "../../🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;

/** 📄️ The crash report the operating system wrote for a pid. */
export type DeathReportV1=Readonly<{path:string;exception:string}>;
/** 🪦️ What is known about a child that died from a signal. */
export type DeathFactsV1=Readonly<{label:string;pid:number|undefined;signal:string|null;status:number|null;stderrTail:string;lines?:number;report?:DeathReportV1;sender?:string;warden?:WardenKillV1}>;
/** 🛡️ The alarm of the host memory warden that ended a process: its alarm id, action, reason, trigger and its words in both languages. */
export type WardenKillV1=Readonly<{alarm:string;action:string;reason:string;trigger:string;text:Readonly<{en:string;de:string}>}>;

const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]??""));

/** 🗣️ The note of a dead child in English, then German (one line each): label, pid, signal, the last stderr lines or the statement that there were none, and the crash report when one was found. */
export function ownedDeathNoteV1(facts:DeathFactsV1):string{
 const lines=(facts.stderrTail.split("\n").map(line=>line.trim()).filter(Boolean)).slice(-(facts.lines??policy.tailLines));
 return (["en","de"] as const).map(language=>{
  const text=texts[language],warden=facts.warden;
  return fill(warden!==undefined?text.diedWarden:facts.sender===undefined?text.died:text.diedSent,{sender:facts.sender??"",alarm:warden?.alarm??"",action:warden?.action??"",reason:warden?.reason??"",trigger:warden?.trigger??"-",detail:warden?.text[language]??"",label:facts.label,pid:facts.pid??"?",signal:facts.signal??"none",status:facts.status??"none",tail:lines.length?lines.join(" | "):text.silent,report:facts.report===undefined?text.noReport:fill(text.report,facts.report)});
 }).join("\n");
}

/** 💀️ The cause of a death the platform reports without a signal: Windows has no signals, a process killed by the system (access violation, heap corruption, memory exhaustion) ends with an NTSTATUS exit code, 32 bit signed or unsigned; undefined for a plain exit. */
export function windowsDeathStatusV1(status:number|null):string|undefined{
 if(status===null)return undefined;
 const signed=status>2147483647?status-4294967296:status;
 return (policy.windowsStatuses as Readonly<Record<string,string>>)[String(signed)]??(signed>=-1073741824&&signed<=-805306369?"NTSTATUS 0x"+(signed+4294967296).toString(16).toUpperCase():undefined);
}

/** ⚰️ Whether a finished child died instead of ending: a signal on POSIX, a fatal NTSTATUS exit code on Windows; the name of the cause or undefined. */
export function deathCauseV1(signal:string|null,status:number|null,platform:NodeJS.Platform=process.platform):string|undefined{
 if(signal!==null)return signal;
 return platform==="win32"?windowsDeathStatusV1(status):undefined;
}

/** 🔎️ The crash report of exactly `pid` (macOS `~/Library/Logs/DiagnosticReports` `*.ips` by their pid field, Windows `%LOCALAPPDATA%\\CrashDumps` `<program>.<pid>.dmp`, files newer than `reportMaximumAgeMilliseconds`): the system writes it a few seconds after the death, so the search repeats every `pollMilliseconds` for up to `waitMilliseconds`; undefined where the system writes none. */
export async function findCrashReportV1(pid:number,options:Readonly<{directory?:string;waitMilliseconds?:number;pollMilliseconds?:number;now?:()=>number;platform?:NodeJS.Platform}>={}):Promise<DeathReportV1|undefined>{
 const platform=options.platform??process.platform,suffix=platform==="win32"?".dmp":".ips",directory=options.directory??(platform==="darwin"?join(homedir(),"Library","Logs","DiagnosticReports"):platform==="win32"?join(process.env.LOCALAPPDATA??join(homedir(),"AppData","Local"),policy.windowsDumpDirectory):undefined);
 if(directory===undefined)return undefined;
 const now=options.now??Date.now,until=now()+(options.waitMilliseconds??policy.reportWaitMilliseconds),poll=options.pollMilliseconds??policy.reportPollMilliseconds;
 for(;;){
  try{
   for(const name of await readdir(directory)){
    if(!name.endsWith(suffix))continue;
    const path=join(directory,name),info=await stat(path);
    if(!info.isFile()||now()-info.mtimeMs>policy.reportMaximumAgeMilliseconds||info.size>policy.reportMaximumBytes)continue;
    if(suffix===".dmp"){if(name.split(".").at(-2)===String(pid))return Object.freeze({path,exception:"minidump"});continue;}
    const body=(await readFile(path,"utf8")).split("\n").slice(1).join("\n");
    try{
     const row=JSON.parse(body) as {pid?:number;exception?:{type?:string;signal?:string};termination?:{namespace?:string;code?:number}};
     if(row.pid===pid)return Object.freeze({path,exception:[row.exception?.type,row.exception?.signal,row.termination?.namespace].filter(Boolean).join(" ")});
    }catch{}
   }
  }catch{}
  if(now()>=until)return undefined;
  await new Promise(resolve=>setTimeout(resolve,poll));
 }
}


/** 📝️ Where every signal a repo tool sends is noted before it is sent (the stop requests of services and the kill records of process trees), so the death of the target can name who sent it. */
export function stopRequestDirectoryV1(base:string=tmpdir(),uid:number|undefined=process.getuid?.()):string{return join(base,"semio-repo",String(uid??"user"),policy.killRecordDirectory);}

/** 🧾️ One signal sent by this repo's tooling: when, by which pid (and its parent and command), why, and to whom (`target`: a pid, or minus the pid of a process group; absent for a service stop). The key order is the one of the fixture every implementation (Rust, TypeScript, Python oracle) writes byte for byte.
 * @see ./🧪️tests/🧫️kill-record/🔣️.json */
export type KillRecordV1=Readonly<{version:1;at:number;pid:number;ppid:number;command:string;reason:string;target?:number;signal?:string}>;

/** 🧾️ The line of one record: JSON with the key order of the type, no spaces. */
export function killRecordLineV1(row:KillRecordV1):string{return JSON.stringify({version:1,at:row.at,pid:row.pid,ppid:row.ppid,command:row.command,reason:row.reason,target:row.target,signal:row.signal});}

/** 🏷️ The kind of a free-text reason (`cancellation`, `deadline`, `timeout`, `interrupt`, `warden-cancel`, `lease-revoke`, `parent-exit`), `other` when none of the declared patterns fits. */
export function killReasonKindV1(reason:string):string{return policy.reasonKinds.find(([pattern])=>new RegExp(pattern,"u").test(reason))?.[1]??"other";}

/** 📝️ Notes that this process is about to send `signal` to `target` for `reason`, or (without target) to stop services; best effort, old notes are removed. Returns the record written. */
export function recordKillV1(input:Readonly<{reason:string;target?:number;signal?:string}>,directory:string=stopRequestDirectoryV1(),now:number=Date.now()):KillRecordV1|undefined{
 try{
  mkdirSync(directory,{recursive:true,mode:0o700});
  for(const name of readdirSync(directory)){const at=Number(name.split("-")[0]);if(Number.isFinite(at)&&now-at>policy.stopRequestWindowMilliseconds*10)rmSync(join(directory,name),{force:true});}
  const row:KillRecordV1={version:1,at:now,pid:process.pid,ppid:process.ppid,command:process.argv.join(" ").slice(0,300),reason:input.reason,...input.target===undefined?{}:{target:input.target},...input.signal===undefined?{}:{signal:input.signal}};
  writeFileSync(join(directory,now+"-"+process.pid+"-"+(killSequence++)+".json"),killRecordLineV1(row));
  return row;
 }catch{return undefined;}
}
let killSequence=0;

/** 📝️ Notes that this process is about to stop services (`reason`, for example `repo service host stop`). */
export function recordStopRequestV1(reason:string,directory:string=stopRequestDirectoryV1(),now:number=Date.now()):void{recordKillV1({reason},directory,now);}

const readKillRecords=(directory:string,from:number,to:number):KillRecordV1[]=>readdirSync(directory).flatMap(name=>{try{const row=JSON.parse(readFileSync(join(directory,name),"utf8")) as KillRecordV1;return row.at>=from&&row.at<=to?[row]:[];}catch{return [];}}).sort((left,right)=>right.at-left.at);
const describeKill=(row:KillRecordV1,now:number):string=>`${row.reason} [${killReasonKindV1(row.reason)}${row.signal===undefined?"":", "+row.signal}] (pid ${row.pid}, ${row.command.slice(0,80)}, ${Math.round((now-row.at)/1000)} s earlier)`;

/** 🔎️ The newest request to stop services (a record without target) noted within the window before `now`, as one sentence fragment naming the reason, pid and time; undefined when none. */
export function stopRequestSenderV1(directory:string=stopRequestDirectoryV1(),now:number=Date.now()):string|undefined{
 try{const row=readKillRecords(directory,now-policy.stopRequestWindowMilliseconds,now).find(found=>found.target===undefined);return row===undefined?undefined:describeKill(row,now);}catch{return undefined;}
}

/** 🔎️ The newest kill record within the window before `now` that targets `pid` or its process group (`-pid`): who sent which signal and why, so the death note of exactly this pid names its sender; undefined when no record names it. */
export function killSenderV1(pid:number,directory:string=stopRequestDirectoryV1(),now:number=Date.now()):string|undefined{
 try{const row=readKillRecords(directory,now-policy.stopRequestWindowMilliseconds,now).find(found=>found.target===pid||found.target===-pid);return row===undefined?undefined:describeKill(row,now);}catch{return undefined;}
}

/** 🕵️ Every kill record (with a target) written between `from` and `to`, newest first and at most `killRecordSenderLimit`, as sentences: the candidates for a death whose victim pid is unknown, such as a build script below a killed cargo group. */
export function killSendersBetweenV1(from:number,to:number=Date.now(),directory:string=stopRequestDirectoryV1()):readonly string[]{
 try{return readKillRecords(directory,from,to).filter(row=>row.target!==undefined).slice(0,policy.killRecordSenderLimit).map(row=>describeKill(row,to)+" -> "+row.target);}catch{return [];}
}

/** 🛡️ The newest alarm of the host memory warden (`warden/alarms.jsonl` of the host capacity directory) that cancelled or suspended exactly `pid` within the window before `now`, so a death by SIGKILL or SIGSTOP names the warden, the alarm id, the reason and the trigger instead of an unattributed signal; undefined when no alarm names the pid or the log is unreadable.
 * @see ../../🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json */
export function wardenKillSenderV1(pid:number,file:string=join(hostCapacityDirectoryV1(),"warden","alarms.jsonl"),now:number=Date.now(),earliest:number=0):WardenKillV1|undefined{
 try{
  const lines=readFileSync(file,"utf8").split("\n");
  for(let at=lines.length-1;at>=0;at--){
   if(!lines[at])continue;
   const row=JSON.parse(lines[at]!) as {atMs:number;pid:number;action:string;reason:string;id:string;trigger?:string;text:{en:string;de:string}};
   if(now-row.atMs>policy.wardenAlarmWindowMilliseconds)return undefined;
   if(row.atMs>=earliest&&row.atMs<=now&&row.pid===pid&&(row.action==="cancel"||row.action==="suspend"))return Object.freeze({alarm:row.id+"@"+row.atMs,action:row.action,reason:row.reason,trigger:row.trigger??"-",text:row.text});
  }
 }catch{}
 return undefined;
}
