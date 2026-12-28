/** 🪓️ Ends the processes a test sandbox leaves behind: by the path of the sandbox in their command line. Run with `watch` it is the guard of a test runner: it reads sandbox paths from standard input, and when that closes (the runner ended in any way, a kill included) it ends what still runs below them. */
import {spawnSync} from "node:child_process";
import {createInterface} from "node:readline";

const slashed=text=>text.replaceAll("\\","/");

/** ⚖️ Pure rule: the process ids of `rows` whose command line names a path below one of `roots`, never `self`. */
export const sandboxProcessesV1=(rows,roots,self)=>rows.filter(([pid,command])=>pid!==self&&roots.some(root=>slashed(command).includes(slashed(root)+"/"))).map(([pid])=>pid);

/** 📋️ The process table as `[pid, command line]` rows. */
export function processRowsV1(platform=process.platform){
 const listed=platform==="win32"
  ?spawnSync("powershell",["-NoProfile","-Command","Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.CommandLine)\" }"],{encoding:"utf8",maxBuffer:1<<26})
  :spawnSync("ps",["-axww","-o","pid=,command="],{encoding:"utf8",maxBuffer:1<<26});
 return(listed.stdout??"").split("\n").flatMap(line=>{const found=/^\s*(\d+)\s+(.*)$/u.exec(line);return found?[[Number(found[1]),found[2]]]:[];});
}

/** 🪓️ Kills what runs below `roots` and answers the process ids that were there. */
export function endSandboxProcessesV1(roots){
 const found=sandboxProcessesV1(processRowsV1(),roots,process.pid);
 for(const pid of found)try{process.kill(pid,"SIGKILL");}catch{}
 return found;
}

if(process.argv[2]==="watch"){
 const roots=[];
 createInterface({input:process.stdin}).on("line",line=>{if(line)roots.push(line);}).on("close",()=>{endSandboxProcessesV1(roots);process.exit(0);});
}
