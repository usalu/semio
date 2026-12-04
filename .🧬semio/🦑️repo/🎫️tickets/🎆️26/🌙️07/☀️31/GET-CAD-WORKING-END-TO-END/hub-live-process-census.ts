/** 🔎️ Lists local command lines that name either exact authenticated Hub ingress. */
import {spawnSync} from "node:child_process";
import {POSIX_PROCESS_LISTING_V1,WINDOWS_PROCESS_LISTING_V1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
const windows=process.platform==="win32",program=windows?"powershell.exe":"ps",args=windows?["-NoProfile","-NonInteractive","-Command",WINDOWS_PROCESS_LISTING_V1]:[...POSIX_PROCESS_LISTING_V1],result=spawnSync(program,args,{encoding:"utf8",timeout:20000,maxBuffer:33554432,windowsHide:true});
if(result.status!==0||result.error)throw Error("Local process census unavailable");
let rows:{pid:number;command:string}[];
if(windows){const value=JSON.parse(result.stdout);rows=(Array.isArray(value)?value:[value]).map(row=>({pid:row.pid,command:row.command}));}
else rows=result.stdout.trim().split("\n").map(line=>{const match=/^\s*(\d+)\s+(\d+)\s+(.{24})\s+(.*)$/u.exec(line);if(!match)throw Error("Incomplete local process census");return{pid:Number(match[1]),command:match[4]!};});
if(rows.some(row=>!Number.isSafeInteger(row.pid)||typeof row.command!=="string"||!row.command))throw Error("Incomplete local process row");
const selected=rows.filter(row=>row.command.includes("os-hub-ts:two-client-e2e")||row.command.includes("os-hub-ts:test-authenticated-cad")||row.command.includes("test-file")&&row.command.includes("🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🧪️live.ts"));
process.stdout.write(JSON.stringify({version:1,atMs:Date.now(),rows:selected}));
