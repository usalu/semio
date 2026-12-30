/** 🎚️ The mode of the courier, read from the switch of the live tree without loading any of its parts.
 * @see ./🔣️.json the switch
 * @see ../🧬️schema/🔣️.json `Switch` */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json";

export type CourierModeV1="off"|"observe"|"take";

/** ⚖️ The mode the text of the switch states; anything unknown or unreadable is `off`. */
export function judgeCourierModeV1(source:string|undefined):CourierModeV1{
 let mode:unknown;
 try{mode=(JSON.parse(source??"") as {mode?:unknown}|null)?.mode;}catch{}
 return mode==="observe"||mode==="take"?mode:"off";
}

/** 👓️ The mode of the courier in a worktree. */
export function courierModeV1(root:string):CourierModeV1{
 let source:string|undefined;
 try{source=readFileSync(join(root,schema.definitions.Policy.const.switchPath),"utf8");}catch{}
 return judgeCourierModeV1(source);
}
