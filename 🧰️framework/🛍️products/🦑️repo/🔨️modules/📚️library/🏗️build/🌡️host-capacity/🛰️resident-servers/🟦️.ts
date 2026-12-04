import {resolveHostCapacityLanguageV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import table from "./🔣️.json" with {type:"json"};

/** 📋️ The authored table of resident servers: the argument prefixes (and optional flag) of root commands that serve interactively for a long time. */
export type ResidentServerTableV1=Readonly<{version:1;rows:readonly Readonly<{segments:readonly string[];flag?:string;retainReservation?:boolean}>[];messages:Readonly<Record<"en"|"de",Readonly<{background:string}>>>}>;

/** 🛰️ Whether a root command is a resident interactive server (`dev mcp stdio …`, `dev hub`, `dev playground`, `dev storybook`, `os run … --watch`): its handshake or first answer must never wait for the capacity gate, so its own grant is requested in the background. Pure.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function residentServerV1(args:readonly string[],rows:ResidentServerTableV1=table as ResidentServerTableV1):boolean{
 const head=args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--"));
 return rows.rows.some(row=>row.segments.every((segment,index)=>head[index]===segment)&&(row.flag===undefined||head.includes(row.flag)));
}

/** 🏗️ Whether the resident command holds rebuild capacity for its compiler children. */
export function residentBuildReservationV1(args:readonly string[],rows:ResidentServerTableV1=table as ResidentServerTableV1):boolean{
 return residentServerV1(args,{...rows,rows:rows.rows.filter(row=>row.retainReservation===true)});
}

/** 🗣️ The notice that a resident server answers before its grant: the message of the chosen language with the label filled in. */
export function residentServerNoticeV1(label:string,environment:Readonly<Record<string,string|undefined>>,rows:ResidentServerTableV1=table as ResidentServerTableV1):string{
 return rows.messages[resolveHostCapacityLanguageV1(environment)].background.replace("{label}",label);
}
