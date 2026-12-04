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


/** 📝️ Where the requests to stop a service are noted before the signal is sent, so the death of the stopped process can name who asked. */
export function stopRequestDirectoryV1(base:string=tmpdir(),uid:number|undefined=process.getuid?.()):string{return join(base,"semio-repo",String(uid??"user"),"stop-requests");}

/** 📝️ Notes that this process is about to stop services (`reason`, for example `repo service host stop`), with its pid, parent and command line; best effort, old notes are removed. */
export function recordStopRequestV1(reason:string,directory:string=stopRequestDirectoryV1(),now:number=Date.now()):void{
 try{
  mkdirSync(directory,{recursive:true,mode:0o700});
  for(const name of readdirSync(directory)){const at=Number(name.split("-")[0]);if(Number.isFinite(at)&&now-at>policy.stopRequestWindowMilliseconds*10)rmSync(join(directory,name),{force:true});}
  writeFileSync(join(directory,now+"-"+process.pid+".json"),JSON.stringify({version:1,at:now,pid:process.pid,ppid:process.ppid,reason,command:process.argv.join(" ").slice(0,300)}));
 }catch{}
}

/** 🔎️ The newest request to stop services noted within the window before `now` (a death that follows a `repo service host stop` was asked for by it), as one sentence fragment naming the reason, pid and time; undefined when none. */
export function stopRequestSenderV1(directory:string=stopRequestDirectoryV1(),now:number=Date.now()):string|undefined{
 try{
  let newest:{at:number;pid:number;reason:string}|undefined;
  for(const name of readdirSync(directory)){
   const row=JSON.parse(readFileSync(join(directory,name),"utf8")) as {at:number;pid:number;reason:string};
   if(now-row.at>=0&&now-row.at<=policy.stopRequestWindowMilliseconds&&(newest===undefined||row.at>newest.at))newest=row;
  }
  return newest===undefined?undefined:newest.reason+" (pid "+newest.pid+", "+Math.round((now-newest.at)/1000)+" s earlier)";
 }catch{return undefined;}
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
