/** 🔎 Capture birth identities and command lines for deferred CAD admission. */
import {spawnSync} from "node:child_process";
import {POSIX_PROCESS_LISTING_V1,WINDOWS_PROCESS_LISTING_V1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
const win=process.platform==="win32", result=spawnSync(win?"powershell.exe":"ps",win?["-NoProfile","-NonInteractive","-Command",WINDOWS_PROCESS_LISTING_V1]:[...POSIX_PROCESS_LISTING_V1],{encoding:"utf8",timeout:20000,maxBuffer:33554432,windowsHide:true});
if(result.status!==0||result.error)throw Error("Process census unavailable");
const raw=win?JSON.parse(result.stdout):result.stdout.trim().split("\n").map(line=>{const m=/^\s*(\d+)\s+(\d+)\s+(.{24})\s+(.*)$/u.exec(line);if(!m)throw Error("Incomplete process census");return {pid:Number(m[1]),started:m[3]!.trim(),command:m[4]!.trim()};});
const rows=Array.isArray(raw)?raw:[raw];
if(!rows.length||rows.some(row=>!Number.isSafeInteger(row.pid)||row.pid<=0||typeof row.started!=="string"||!row.started||typeof row.command!=="string"||!row.command))throw Error("Incomplete process identity");
process.stdout.write(JSON.stringify(rows));
