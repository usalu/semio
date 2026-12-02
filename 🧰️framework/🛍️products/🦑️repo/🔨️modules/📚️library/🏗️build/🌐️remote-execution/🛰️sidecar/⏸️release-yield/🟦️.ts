import {spawnSync} from "node:child_process";
import {hostPriorityOrderV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
/** ⏸️ The declared yield policy (`./🧬️schema/🔣️.json`). */
export const RELEASE_YIELD_POLICY_V1=Object.freeze({...policy});

/** 📃️ The command lines of every process of the machine (`ps` on Linux and macOS; none on Windows, where no list is read). */
export function processCommandsV1():readonly string[]{
 if(process.platform==="win32")return[];
 const rows=spawnSync("ps",["-A","-o","args="],{encoding:"utf8"});
 return rows.status===0?rows.stdout.split("\n"):[];
}

/** ⏸️ Whether background automation yields to the build that runs on the machine: a command line that names a release build (`releaseBuildPatterns`) and a class of that build served before the class of the automation in the one priority table of the machine (`hostPriorityOrderV1`, the table of the capacity gate and the scheduler). A pure function of the command lines and the table.
 * @see ./🧪️tests/🟦️.ts */
export function yieldsToReleaseBuildV1(commands:readonly string[],order:(name:string)=>number=hostPriorityOrderV1):boolean{
 if(order(policy.releaseBuildClass)>=order(policy.automationClass))return false;
 const patterns=policy.releaseBuildPatterns.map(pattern=>new RegExp(pattern,"u"));
 return commands.some(line=>patterns.some(pattern=>pattern.test(line.trim())));
}

let seen:{atMs:number;value:boolean}|undefined;
/** ⏸️ Whether a release build runs on this machine now, read from the process list at most every `processListMaximumAgeMilliseconds` (the loops of the automation ask often; one `ps` serves them all). */
export function releaseBuildRunningV1(now:number=Date.now(),commands:()=>readonly string[]=processCommandsV1):boolean{
 if(seen===undefined||now-seen.atMs>=policy.processListMaximumAgeMilliseconds||now<seen.atMs)seen={atMs:now,value:yieldsToReleaseBuildV1(commands())};
 return seen.value;
}

/** 🧹️ Forgets the last reading of the process list (tests). */
export function forgetReleaseBuildReadingV1():void{seen=undefined;}
