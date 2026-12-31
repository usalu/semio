import {resolveHostCapacityLanguageV1,type HostCapacityPolicyV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {hostClassBoundV1,measuredHostPeakV1,type HostEstimateStoreV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import table from "./🔣️.json" with {type:"json"};
import {hostCapacityDirectoryV1,learnableHostRunV1,recordHostOutcomeV1,updateHostEstimateStoreV1,type HostRunV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";

/** 📋️ The authored table of resident servers: the argument prefixes (and optional flag) of root commands that serve interactively for a long time. */
export type ResidentServerTableV1=Readonly<{version:1;orchestrators?:readonly Readonly<{segments:readonly string[];megabytes:number}>[];rows:readonly Readonly<{segments:readonly string[];flag?:string;retainReservation?:boolean;observedPeakMegabytes?:number;priorMegabytes?:number;serviceMegabytes?:number}>[];learning:Readonly<{stepMegabytes:number}>;level:Readonly<{marginMegabytes:number}>;messages:Readonly<Record<"en"|"de",Readonly<{background:string}>>>}>;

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

/** 🧮️ What the root of a resident build server books for itself before its class measured anything: the authored prior (`priorMegabytes`), or the measured resident peak (`observedPeakMegabytes`) plus the margin of the estimates, rounded up to the step of the table, or undefined for a command that books the flat command grant. The grant is never a number chosen by hand: the warden ends a root that runs above it.
 * @see ./🧬️schema/🔣️.json */
export function residentRootPriorMegabytesV1(args:readonly string[],policy:HostCapacityPolicyV1,rows:ResidentServerTableV1=table as ResidentServerTableV1):number|undefined{
 const head=args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--")),row=rows.rows.find(row=>(row.priorMegabytes!==undefined||row.observedPeakMegabytes!==undefined)&&row.segments.every((segment,index)=>head[index]===segment)&&(row.flag===undefined||head.includes(row.flag)));
 return row?.priorMegabytes??(row?.observedPeakMegabytes===undefined?undefined:stepUpV1(row.observedPeakMegabytes*(10000+policy.estimates.marginBasisPoints)/10000,rows.learning.stepMegabytes));
}

/** 🎓️ The class a resident build root learns its footprint in: its leading words (`dev-playground-layout`), so a playground never learns from another product. */
export function residentRootLineageV1(args:readonly string[]):readonly string[]{
 return Object.freeze(["resident-root",args.slice(0,3).filter(word=>!word.startsWith("-")).join("-")]);
}

/** 🌳️ What the root of a resident build server books for itself: the prior of its row until its class measured enough runs, then the peak it measured (quantile and margin of the estimates) rounded up to the step of the table and kept within the least and the most a phase may book, never below the prior (a run that ended early or was ended by the warden measures less than a run that served: learning raises the grant, a lower one is a new measurement of the table, never the arithmetic of short runs; incident 2026-12-16: eleven short runs lowered the grant from 1792 to 512 MB and the warden ended the driver at 2392 MB); undefined for a command that books the flat command grant.
 * @see ./🧪️tests/🟦️.ts */
export function residentRootReservationV1(args:readonly string[],policy:HostCapacityPolicyV1,store:HostEstimateStoreV1,nowMs:number,rows:ResidentServerTableV1=table as ResidentServerTableV1):number|undefined{
 const prior=residentRootPriorMegabytesV1(args,policy,rows);
 if(prior===undefined)return undefined;
 const measured=measuredHostPeakV1(policy,store,residentRootLineageV1(args),nowMs);
 return measured===undefined?prior:Math.min(policy.estimates.maximumPhaseMegabytes??Infinity,Math.max(prior,policy.estimates.minimumMegabytes,stepUpV1(measured,rows.learning.stepMegabytes)));
}

/** 📏️ Records completed post-admission tree peaks separately from the historical root class. */
export function residentRootPhaseLearningV1(args:readonly string[],policy:HostCapacityPolicyV1,megabytes:number,environment:NodeJS.ProcessEnv):((run:HostRunV1)=>Promise<void>){
 const lineage=["resident-root-phase",residentRootLineageV1(args)[1]+":post-admission-v1"],directory=hostCapacityDirectoryV1(environment);
 return async run=>{if(!learnableHostRunV1(run.status,{pressured:run.pressured,limited:run.limited})||run.peakMegabytes<=0)return;await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,lineage,{operation:"command",jobs:run.jobs,peakMegabytes:run.peakMegabytes,defaultMegabytes:megabytes,activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}));};
}

const stepUpV1=(megabytes:number,step:number):number=>Math.ceil(megabytes/step)*step;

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

/** 🎻️ The memory a build orchestrator holds for itself (`dev playground …`): the authored measure of its row, or what the process already holds when that is more; `undefined` for every other command. Pure.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🎻️orchestrator/🟦️.ts */
export function residentOrchestratorMegabytesV1(args:readonly string[],residentMegabytes:number,rows:ResidentServerTableV1=table as ResidentServerTableV1):number|undefined{
 const head=args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--")),row=rows.orchestrators?.find(row=>row.segments.every((segment,index)=>head[index]===segment));
 return row===undefined?undefined:Math.max(row.megabytes,Math.ceil(residentMegabytes));
}
