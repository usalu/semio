import {stat} from "node:fs/promises";
import {join} from "node:path";
import {sleepUnlessAborted} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {observeTreeMegabytesV1,runHostCommandV1,type HostCommandRunnerV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {WINDOWS_PROCESS_LISTING_V1} from "../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import {boundFsmonitorV1,fsmonitorPidsV1,fsmonitorRunsV1,fsmonitorWorktreeFromDirsV1,fsmonitorWorktreeV1,stopFsmonitorV1,type FsmonitorPortsV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧯️ The ports of the bound of git's fsmonitor daemon on this machine (see `boundFsmonitorV1` and `Fsmonitor` in `./🧬️schema/🔣️.json`): on macOS the `git fsmonitor--daemon run` processes of `ps`, each attributed to a worktree by the IPC socket `lsof` lists or, when git bound the socket by its bare name (a directory too long for the address), by the first numbered directory the daemon holds that has a `.git`; on Windows the PowerShell process listing, attributed only when the machine runs a single such daemon and `git fsmonitor--daemon status` of the worktree answers that one runs; on Linux none (the replica leaves `core.fsmonitor=false` there). Bytes are the footprint through `observeTreeMegabytesV1`.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts */
export function systemFsmonitorPortsV1(platform:NodeJS.Platform=process.platform,run:HostCommandRunnerV1=runHostCommandV1,measure:(pid:number)=>Promise<number|null>=pid=>observeTreeMegabytesV1(pid)):FsmonitorPortsV1{
 const quiet=(command:string,args:readonly string[]):Promise<string>=>run(command,args).catch(()=>"");
 const served=async(pid:number):Promise<string|undefined>=>{
  const socket=fsmonitorWorktreeV1(await quiet("lsof",["-a","-p",String(pid),"-U","-Fn"]));
  if(socket!==undefined)return socket;
  const directory=fsmonitorWorktreeFromDirsV1(await quiet("lsof",["-a","-p",String(pid),"-Fftn"]));
  return directory!==undefined&&await stat(join(directory,".git")).then(()=>true,()=>false)?directory:undefined;
 };
 return {
  daemons:async worktree=>{
   if(platform==="darwin")return Promise.all(fsmonitorPidsV1(await quiet("ps",["-axo","pid=,command="])).map(async pid=>({pid,worktree:await served(pid)})));
   if(platform!=="win32")return [];
   const rows=JSON.parse((await quiet("powershell.exe",["-NoProfile","-NonInteractive","-Command",WINDOWS_PROCESS_LISTING_V1])).trim()||"[]") as unknown,list=(Array.isArray(rows)?rows:[rows]) as {pid?:unknown;command?:unknown}[],pids=fsmonitorPidsV1(list.map(row=>`${String(row.pid)} ${String(row.command)}`).join("\n"));
   return pids.length===1&&await fsmonitorRunsV1(worktree)?[{pid:pids[0]!,worktree}]:pids.map(pid=>({pid,worktree:undefined}));
  },
  bytes:async pid=>{const megabytes=await measure(pid).catch(()=>null);return megabytes===null?null:megabytes*1_048_576;},
  stop:worktree=>stopFsmonitorV1(worktree)
 };
}

/** 🔔️ One line about a daemon above the bound, English and German. */
export function fsmonitorTextV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,number>>):string{
 const fill=(language:"en"|"de"):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""));
 return `${fill("en")} / ${fill("de")}`;
}

/** 🛡️ Holds the fsmonitor daemon of a worktree below the bound until the signal aborts: one `boundFsmonitorV1` check at once and then every `checkMilliseconds`, on macOS and Windows only; each daemon found above the bound is said once per check. Never throws. */
export async function keepFsmonitorBoundV1(input:Readonly<{worktree:string;signal:AbortSignal;write:(line:string)=>void;platform?:NodeJS.Platform;ports?:FsmonitorPortsV1;maximumBytes?:number;wait?:(milliseconds:number,signal:AbortSignal)=>Promise<void>}>):Promise<void>{
 const platform=input.platform??process.platform,{maximumBytes:declared,checkMilliseconds}=schema.definitions.Fsmonitor.const,maximumBytes=input.maximumBytes??declared,wait=input.wait??sleepUnlessAborted;
 if(platform!=="darwin"&&platform!=="win32")return;
 const ports=input.ports??systemFsmonitorPortsV1(platform);
 while(!input.signal.aborted){
  const found=await boundFsmonitorV1(input.worktree,maximumBytes,ports);
  if(found!==undefined&&found.bytes>maximumBytes)input.write(fsmonitorTextV1(found.stopped?"stopped":"kept",{pid:found.pid,megabytes:Math.round(found.bytes/1_048_576),maximum:Math.round(maximumBytes/1_048_576)}));
  await wait(checkMilliseconds,input.signal);
 }
}
