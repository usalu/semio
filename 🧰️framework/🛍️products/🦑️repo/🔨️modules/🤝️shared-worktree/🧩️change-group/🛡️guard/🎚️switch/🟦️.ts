/** 🎚️ The switch of the guard, read without loading the guard, its journal index or a parser.
 * @see ../🔣️.json the switch
 * @see ../../🧬️schema/🔣️.json `GuardSwitch` */
import {readFileSync} from "node:fs";
import {hostname} from "node:os";
import {join} from "node:path";

export type GuardSwitchV1=Readonly<{mode:"off"|"observe"|"hold";machines:readonly string[]}>;
export const GUARD_SWITCH_PATH_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🛡️guard/🔣️.json";

/** 🏷️ The fleet name of this machine: the origin its replica daemon hands to the sidecars, since a host may be called anything; for a given host, or without an origin, the host name (`g1-m21` for `semio-g1-m21.local`). */
export const guardMachineV1=(host?:string,origin:string|undefined=process.env.SEMIO_FLEET_ORIGIN):string=>host===undefined&&origin?origin:(host??hostname()).toLowerCase().split(".")[0]!.replace(/^semio-/u,"");

/** ⚖️ What this machine does by the text of the switch: `hold` only on a listed machine of a holding switch, `observe` elsewhere or when it says so, `off` for everything unknown or unreadable. */
export function judgeGuardModeV1(source:string|undefined,machine:string):GuardSwitchV1["mode"]{
 let set:Partial<GuardSwitchV1>|null=null;
 try{set=JSON.parse(source??"") as Partial<GuardSwitchV1>|null;}catch{}
 if(set?.mode==="observe")return "observe";
 if(set?.mode!=="hold"||!Array.isArray(set.machines))return "off";
 return set.machines.some(name=>name==="*"||name===machine)?"hold":"observe";
}

/** 👓️ The mode of the guard of this machine in a worktree. */
export function guardModeV1(root:string,machine:string=guardMachineV1()):GuardSwitchV1["mode"]{
 let source:string|undefined;
 try{source=readFileSync(join(root,GUARD_SWITCH_PATH_V1),"utf8");}catch{}
 return judgeGuardModeV1(source,machine);
}
