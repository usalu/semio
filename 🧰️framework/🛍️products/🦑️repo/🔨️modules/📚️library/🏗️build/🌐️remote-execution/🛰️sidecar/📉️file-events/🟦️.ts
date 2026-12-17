import fleet from"../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json"with{type:"json"};
import{createFileEventBudgetV1,createFileEventGateV1}from"../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧮️event-budget/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
const policy=schema.definitions.Policy.const;
/** 📉️ The declared file events per minute of one sidecar role or service; an undeclared name is refused. @see ./🧬️schema/🔣️.json */
export function sidecarFileEventRowV1(kind:"role"|"service",name:string):number{
 const row=(kind==="role"?policy.roles:policy.services) as Readonly<Record<string,number>>,value=row[name];
 if(typeof value!=="number")throw Error("sidecar-file-events:undeclared "+kind+" "+name);
 return value;
}
/** 🫀️ The gate of one sidecar role's writes: its declared budget, slower beyond it, never silent for longer than the floor. The cost of one write is the number of events it causes ({@link fleet} `fileEvents.costs`). */
export function sidecarFileEventGateV1(kind:"role"|"service",name:string,now:()=>number=()=>Date.now()):Readonly<{allow:(events:number)=>boolean}>{
 return createFileEventGateV1(createFileEventBudgetV1({maximumPerMinute:sidecarFileEventRowV1(kind,name),windowMilliseconds:policy.windowMilliseconds},now),{floorMilliseconds:policy.floorMilliseconds},now);
}
/** 💲️ The events one atomic write (temporary file, rename) causes. */
export const sidecarWriteEventsV1:number=fleet.definitions.Policy.const.fileEvents.costs.rewrite;
