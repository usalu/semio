import {resolveHostCapacityLanguageV1,type HostCapacityPolicyV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {hostClassBoundV1,type HostEstimateStoreV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import table from "./🔣️.json" with {type:"json"};

/** 📋️ The authored table of resident servers: the argument prefixes (and optional flag) of root commands that serve interactively for a long time. */
export type ResidentServerTableV1=Readonly<{version:1;rows:readonly Readonly<{segments:readonly string[];flag?:string;retainReservation?:boolean;grantMegabytes?:number;serviceMegabytes?:number}>[];messages:Readonly<Record<"en"|"de",Readonly<{background:string}>>>}>;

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

/** 🛎️ The measured footprint a long-lived idle service books for its whole life (`serviceMegabytes` of its row), or undefined for a command that books the flat command grant: a stdio server holds a few hundred megabytes and the work it delegates takes its own grants, so a 768 MB command admission for its whole life only starves everyone else.
 * @see ./🧬️schema/🔣️.json */
export function residentServiceMegabytesV1(args:readonly string[],rows:ResidentServerTableV1=table as ResidentServerTableV1):number|undefined{
 const head=args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--"));
 return rows.rows.find(row=>row.serviceMegabytes!==undefined&&row.segments.every((segment,index)=>head[index]===segment)&&(row.flag===undefined||head.includes(row.flag)))?.serviceMegabytes;
}

/** 🧮️ What the root of a resident build server books for itself (`grantMegabytes` of its row: root, its bootstrap and its Vite worker, not the stages it starts), or undefined for a command that books the flat command grant.
 * @see ./🧬️schema/🔣️.json */
export function residentGrantMegabytesV1(args:readonly string[],rows:ResidentServerTableV1=table as ResidentServerTableV1):number|undefined{
 const head=args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--"));
 return rows.rows.find(row=>row.grantMegabytes!==undefined&&row.segments.every((segment,index)=>head[index]===segment)&&(row.flag===undefined||head.includes(row.flag)))?.grantMegabytes;
}

/** 🗣️ The notice that a resident server answers before its grant: the message of the chosen language with the label filled in. */
export function residentServerNoticeV1(label:string,environment:Readonly<Record<string,string|undefined>>,rows:ResidentServerTableV1=table as ResidentServerTableV1):string{
 return rows.messages[resolveHostCapacityLanguageV1(environment)].background.replace("{label}",label);
}

/** 🎓️ The class a resident service learns its footprint in: its leading words (`dev mcp stdio`), so a stdio server never learns from a playground. */
export function residentServiceLineageV1(args:readonly string[]):readonly string[]{
 return Object.freeze(["resident-service",args.slice(0,3).filter(word=>!word.startsWith("-")).join("-")]);
}

/** 🛎️ What a resident service books: the authored prior of its row until its class measured how much resident memory it holds, then that measured peak with the margin of the estimates, never over the prior and never under the idle floor of services; undefined for a command that is no service.
 * @see ./🧪️tests/🟦️.ts */
export function residentServiceReservationV1(args:readonly string[],policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,nowMs:number,rows:ResidentServerTableV1=table as ResidentServerTableV1):number|undefined{
 const prior=residentServiceMegabytesV1(args,rows);
 if(prior===undefined)return undefined;
 const bound=hostClassBoundV1(policy,store,residentServiceLineageV1(args),nowMs);
 return bound.source==="measured"?Math.min(prior,Math.max(policy.memory.idle?.serviceKeepMegabytes??1,bound.megabytes)):prior;
}
