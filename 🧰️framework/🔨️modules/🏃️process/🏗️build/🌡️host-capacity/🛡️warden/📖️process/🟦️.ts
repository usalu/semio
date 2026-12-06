import {spawnSync} from "node:child_process";
import {createRequire} from "node:module";
import {join} from "node:path";
import {readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
const POLICY=schema.definitions.Policy.const,HOST_WARDEN_TABLE_V1=schema.definitions.Table.const;

export const wardenLocaleV1=(platform:NodeJS.Platform):Record<string,string>=>{const locale=(HOST_WARDEN_TABLE_V1.locale as Record<string,string>)[platform];return locale===undefined?{}:{LC_ALL:locale};};

/** ⏱️ Reads the start text of one process (`ps -o lstart= -p`), retrying twice when the command times out on a loaded host; the empty text where the platform has no such command or the process is gone. */
export function wardenProcessStartV1(pid:number,platform:NodeJS.Platform=process.platform):string{
 if(platform==="win32"){const read=readProcessStartV1(pid,platform);return typeof read==="number"?String(read):"";}
 const table=HOST_WARDEN_TABLE_V1.start;
 for(let attempt=0;attempt<3;attempt++){const done=spawnSync(table.command,[...table.arguments,String(pid)],{windowsHide:true,encoding:"utf8",env:{...process.env,...wardenLocaleV1(platform)},timeout:POLICY.commandMilliseconds});if(done.status===0)return done.stdout.trim();if(done.error===undefined&&done.signal===null)break;}
 return "";
}

/** ⏸️ Checks the current POSIX stop state before honoring an open pause receipt. */
export function wardenProcessStoppedV1(pid:number):boolean{
 if(process.platform==="win32")return false;
 const read=spawnSync(HOST_WARDEN_TABLE_V1.start.command,["-o","state=","-p",String(pid)],{encoding:"utf8",env:{...process.env,...wardenLocaleV1(process.platform)},timeout:POLICY.commandMilliseconds});
 return read.status===0&&read.stdout.trimStart().startsWith("T");
}

/** 🗂️ The directory of the warden below the machine-wide host capacity directory. */
export function hostWardenDirectoryV1(hostCapacityDirectory?:string):string{
 const base=hostCapacityDirectory??(createRequire(import.meta.url)("../../🎫️gate/📖️status/🟦️.ts") as typeof import("../../🎫️gate/📖️status/🟦️.ts")).hostCapacityDirectoryV1();
 return join(base,POLICY.directory);
}

