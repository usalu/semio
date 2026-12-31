import {execFile} from "node:child_process";
import {readHostCapacityPlanV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import type {HostGrantV1,HostWaiterV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import type {RemoteExecutionNeedClassV1} from "../../../🌡️load/🧮️need/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.policy,attended=policy.attended;
type SideBySideV1=Readonly<{needClass:RemoteExecutionNeedClassV1;megabytes:number;cores:number;attended:boolean}>;

/** ⌨️ Milliseconds since keyboard or mouse of this machine were last used; `null` where it cannot be read. Reads that one number and nothing about the input. */
export const personIdleMillisecondsV1=(platform:NodeJS.Platform=process.platform):Promise<number|null>=>{
 const system=(attended.idle as Readonly<Record<string,typeof attended.idle.darwin|null>>)[platform];
 return system===undefined||system===null?Promise.resolve(null):new Promise(done=>{execFile(system.command[0]!,system.command.slice(1),{timeout:5000,encoding:"utf8"},(error,text)=>{const found=error===null?new RegExp(system.pattern,"u").exec(text)?.[1]:undefined;done(found===undefined?null:Number(found)/system.unitsPerMillisecond);});});
};

/** 👤️ Whether somebody works at this machine: a recent or unreadable input, or work of its own that is booked or waits; lent work, resident services and grants as old as a standing service do not count. Pure. */
export function attendedV1(input:Readonly<{idleMilliseconds:number|null;grants:readonly Pick<HostGrantV1,"operation"|"priority"|"admittedAtMs">[];waiters:readonly Readonly<{request:Pick<HostWaiterV1["request"],"operation"|"priority">}>[];nowMs:number}>):boolean{
 const own=(row:Readonly<{operation:string;priority?:string}>):boolean=>row.priority!=="lent"&&row.operation!==attended.residentOperation;
 return input.idleMilliseconds===null||input.idleMilliseconds<attended.idleMilliseconds||input.grants.some(row=>own(row)&&input.nowMs-row.admittedAtMs<attended.standingMilliseconds)||input.waiters.some(row=>own(row.request));
}

/** 🏷️ Whether jobs of this gate class may run units side by side. Pure. */
export const sideBySideClassV1=(needClass:RemoteExecutionNeedClassV1):boolean=>(policy.needClasses as readonly string[]).includes(needClass);

/** 🔢️ How many units a lent build may run at once in `megabytes` on a machine with `cores`: 1 for every class but a Cargo build. Pure.
 * @see ./🧬️schema/🔣️.json */
export const sideBySideJobsV1=(input:SideBySideV1):number=>sideBySideClassV1(input.needClass)?Math.max(1,Math.min(input.attended?attended.maximumJobs:policy.maximumJobs,Math.floor(input.megabytes/policy.megabytesPerJob),Math.floor(input.cores)-policy.coresKept)):1;

/** 🤝️ The environment a lent job inherits, its plan naming the jobs it may run at once (`sideBySideJobsV1`); the grant, its memory and every other value stay. An environment without a readable plan stays as it is.
 * @see ../../../🧪️tests/🎟️lease/🤝️side-by-side/🟦️.ts */
export function sideBySideEnvironmentV1(environment:Readonly<Record<string,string>>,input:SideBySideV1):Readonly<Record<string,string>>{
 const plan=readHostCapacityPlanV1(environment),jobs=sideBySideJobsV1(input);
 if(plan===undefined||jobs<=plan.jobs)return environment;
 const name=Object.keys(environment).find(key=>{try{return JSON.parse(environment[key]!)?.id===plan.id;}catch{return false;}});
 return name===undefined?environment:{...environment,[name]:JSON.stringify({...plan,jobs,cpu:jobs})};
}
