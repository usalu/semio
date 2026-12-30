import {schedulerDrainBothV1,schedulerDrainTimeV1} from "../../🚰️drain/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../🚀️offload/📐️policy/🟦️.ts";
import {remoteExecutionMatchPropertiesV1,type RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {REMOTE_OPERATION_PROPERTY_V1,remoteOperationTextV1,remoteOperationUsableMegabytesV1} from "../../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import {placementBookedMegabytesV1,placementSparedV1,placementHasHeadroomV1,placementKeyV1,placementNeedWhyV1,placementOperationRoomV1,placementRequiredV1,placementServesV1,type PlacementOperationV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1,type RemoteExecutionLoadTableV1} from "../🟦️.ts";

/** 🧭️ Why one worker takes or does not take an action: `open` it can; `requester` and `tried` exclude it by identity; `platform` it lacks a required property (the pin is not one: it is counted apart); `not-serving` it serves only recovery operations until its implementation is promoted and this is none; `drained` an operator marked it at the hub until a stated time; `draining`, `slots`, `cooling`, `need`, `silent`, `pressure`, `headroom`, `memory` (the free memory of its capacity ledger is below the declared peak), `reserved` (the strained coordinator, left out while another machine can take the action), `generation` (an older generation that reports no free physical memory, which a remote operation is judged by) and `physical` (the physical memory above the reserve is below the declared peak) are the ways it has no room; `absent` is a pinned machine that has no registered worker. */
export type PlacementStandingStateV1="open"|"requester"|"tried"|"platform"|"not-serving"|"drained"|"draining"|"slots"|"cooling"|"need"|"silent"|"pressure"|"headroom"|"memory"|"generation"|"physical"|"reserved"|"absent";

/** 👷️ One worker's standing for one action: the identity that names it (origin, else name), its state and the reason in English and German. */
export type PlacementStandingRowV1=Readonly<{key:string;state:PlacementStandingStateV1;why:string;have?:number;need?:number}>;

/** 🔢️ How the fleet stands for one action: all workers, those whose platform and identity fit it with the pin left out (`compatible`: every truly capable worker, whatever the pin of this one attempt says), those with headroom, those that are both without the pin (`fit`), the pinned origin if the action names one, and one row per worker. */
export type PlacementStandingV1=Readonly<{workers:number;compatible:number;headroom:number;fit:number;pin?:string;rows:readonly PlacementStandingRowV1[]}>;

const bilingual=(en:string,de:string):string=>`${en} / ${de}`;

function lacking(required:readonly RemoteExecutionPropertyV1[],offered:readonly RemoteExecutionPropertyV1[]):RemoteExecutionPropertyV1|undefined{
 return remoteExecutionMatchPropertiesV1(required).find(row=>!offered.some(have=>have.name===row.name&&have.value===row.value));
}

function noRoomV1(worker:PlacementWorkerV1,entry:RemoteExecutionLoadEntryV1|undefined,nowMs:number,operation:PlacementOperationV1):Readonly<{state:PlacementStandingStateV1;why:string;have?:number;need?:number}>{
 const peak=operation.needClass===undefined?placementBookedMegabytesV1(operation.peakMegabytes):operation.peakMegabytes??0,report=entry?.report;
 if(worker.drained!==undefined)return{state:"drained",why:schedulerDrainBothV1("drained",{until:schedulerDrainTimeV1(worker.drained.untilMs),reason:worker.drained.reason})};
 if(worker.draining)return{state:"draining",why:bilingual("is draining","fährt herunter")};
 if(worker.running>=worker.concurrency)return{state:"slots",why:bilingual(`all ${worker.concurrency} action slots are taken`,`alle ${worker.concurrency} Aktionsplätze sind belegt`)};
 if(nowMs<worker.refusedUntilMs)return{state:"cooling",why:bilingual(`cooling down for ${Math.ceil((worker.refusedUntilMs-nowMs)/1000)} s after a refusal`,`kühlt noch ${Math.ceil((worker.refusedUntilMs-nowMs)/1000)} s nach einer Ablehnung ab`)};
 if(operation.needClass!==undefined)return{state:"need",why:placementNeedWhyV1(worker,entry,operation.needClass,peak>0?peak:undefined)};
 const cooling=(worker.cooldowns??[]).find(row=>nowMs<row.untilMs&&peak>=row.peakMegabytes);
 if(cooling!==undefined)return{state:"cooling",why:bilingual(`cooling down for ${Math.ceil((cooling.untilMs-nowMs)/1000)} s for actions of ${cooling.peakMegabytes} MB and more`,`kühlt noch ${Math.ceil((cooling.untilMs-nowMs)/1000)} s für Aktionen ab ${cooling.peakMegabytes} MB ab`)};
 if(report===undefined)return{state:"silent",why:bilingual("has not reported its memory","hat seinen Speicher nicht gemeldet")};
 if(report.pressure==="critical")return{state:"pressure",why:bilingual("memory pressure is critical","der Speicherdruck ist kritisch")};
 if(!report.headroom)return{state:"headroom",why:bilingual("its own admission reports no headroom","die eigene Zulassung meldet keinen Spielraum")};
 if(operation.platform.some(item=>item.name===REMOTE_OPERATION_PROPERTY_V1)){
  if(report.need===undefined)return{state:"generation",why:bilingual("runs an older generation that reports no free physical memory","läuft in einer älteren Generation, die keinen freien physischen Speicher meldet")};
  const usable=remoteOperationUsableMegabytesV1(report.need.availableMegabytes)-(worker.committedMegabytes??0);
  if(usable<peak)return{state:"physical",have:Math.max(0,usable),need:peak,why:bilingual(`${Math.max(0,usable)} MB of physical memory are usable above the reserve, the action needs ${peak} MB`,`${Math.max(0,usable)} MB physischer Speicher sind über der Reserve nutzbar, die Aktion braucht ${peak} MB`)};
 }
 const ledger=report.need?.ledger,free=placementOperationRoomV1(worker,entry,operation.platform);
 if(ledger!==undefined&&ledger.roomMegabytes<report.freeMegabytes)return{state:"memory",have:free,need:peak,why:bilingual(`its own lease admits ${free} MB for a lent action now (${ledger.limit}), the action needs ${peak} MB`,`die eigene Zusage lässt jetzt ${free} MB für eine verliehene Aktion zu (${ledger.limit}), die Aktion braucht ${peak} MB`)};
 return{state:"memory",have:free,need:peak,why:bilingual(`${free} MB are free in its capacity ledger above the machine floor, the action needs ${peak} MB`,`${free} MB sind in seinem Kapazitätsbuch über der Maschinenreserve frei, die Aktion braucht ${peak} MB`)};
}

/** 🗣️ How every registered worker stands for one action, and why not when it does not take it: identity (never its requester, not one that failed it), platform (the first required property it lacks, with what it offers), what it serves (a worker that serves only recovery operations takes no other), then its room (draining, slots, refusal cool-down, the need decision of a gate class, no report, critical pressure, its own admission, free memory). The pin (`semio-pin`) is not a worker's fault: `compatible` and the rows ignore it, `pin` names it and a pinned origin without a worker gets an `absent` row, so a decline of one pinned attempt still shows what the whole fleet could do. Pure; the same predicates as `placementCompatibleV1` and `placementHasHeadroomV1`, which decide.
 * @see ../🟦️.ts */
export function placementStandingV1(operation:PlacementOperationV1,workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">,nowMs:number):PlacementStandingV1{
 const required=placementRequiredV1(operation.platform,operation.requester===undefined?undefined:table.get(operation.requester)),pinName=OFFLOAD_POLICY_V1.property.pin,pin=required.find(row=>row.name===pinName)?.value,open=required.filter(row=>row.name!==pinName);
 const rows:PlacementStandingRowV1[]=[];let compatible=0,headroom=0,fit=0;
 for(const worker of workers){
  const key=placementKeyV1(worker),entry=table.get(worker.origin),room=placementHasHeadroomV1(worker,entry,nowMs,operation.peakMegabytes??0,operation.needClass,operation.platform),missing=lacking(open,worker.properties);
  if(room)headroom++;
  if(operation.tried.has(key)){rows.push({key,state:"tried",why:bilingual("refused or failed this action before","hat diese Aktion schon abgelehnt oder verfehlt")});continue;}
  if(key===operation.requester){rows.push({key,state:"requester",why:bilingual("is the worker of the machine that asks, never given its own action","ist der Worker der anfragenden Maschine, bekommt nie die eigene Aktion")});continue;}
  if(missing!==undefined){const offered=worker.properties.filter(row=>row.name===missing.name).map(row=>row.value).join(",");rows.push({key,state:"platform",why:bilingual(`lacks ${missing.name}=${missing.value} (offers ${offered===""?"nothing":offered})`,`bietet ${missing.name}=${missing.value} nicht (hat ${offered===""?"nichts":offered})`)});continue;}
  if(!placementServesV1(operation.platform,worker.properties)){rows.push({key,state:"not-serving",why:bilingual(remoteOperationTextV1("en","standing.not-serving"),remoteOperationTextV1("de","standing.not-serving"))});continue;}
  compatible++;
  if(room&&placementSparedV1(operation,worker,workers,table,required,nowMs)){rows.push({key,state:"reserved",why:bilingual("is the coordinator and keeps its load and memory for its own services while another machine can take this action","ist der Koordinator und behält Last und Speicher für seine eigenen Dienste, solange ein anderer Rechner diese Aktion übernehmen kann")});continue;}
  if(room){fit++;rows.push({key,state:"open",why:bilingual("has room","hat Platz")});continue;}
  rows.push({key,...noRoomV1(worker,entry,nowMs,operation)});
 }
 if(pin!==undefined&&!workers.some(worker=>placementKeyV1(worker)===pin))rows.push({key:pin,state:"absent",why:bilingual("is pinned but has no registered worker","ist fixiert, hat aber keinen angemeldeten Worker")});
 return Object.freeze({workers:workers.length,compatible,headroom,fit,...pin===undefined?{}:{pin},rows:Object.freeze(rows)});
}

/** 📌️ The one-clause answer for a pinned action: which predicate excluded the pinned worker (`<origin> excluded by <state>`, with `: <have> of <need> MB` when memory decided), or `undefined` when the action is not pinned or the pinned worker stands open. The state names are closed and carry no remote text, so the clause is safe to show a requester.
 * @see ../../../../🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json */
export function placementStandingPinClauseV1(standing:PlacementStandingV1):string|undefined{
 const row=standing.pin===undefined?undefined:standing.rows.find(item=>item.key===standing.pin);
 if(row===undefined||row.state==="open")return undefined;
 return `${row.key} excluded by ${row.state}${row.have!==undefined&&row.need!==undefined?`: ${row.have} of ${row.need} MB`:""}`;
}

/** 💬️ The reason of every worker as one text: workers with the same reason are named together (`; g1-m01, g1-m02: reason`), the groups in the order of their first worker, cut at `maximumCharacters` with a count of the workers left out. */
export function placementStandingTextV1(standing:PlacementStandingV1,maximumCharacters:number=1400):string{
 const groups=new Map<string,string[]>();
 for(const row of standing.rows){const names=groups.get(row.why)??[];names.push(row.key);groups.set(row.why,names);}
 let text="",left=0;
 for(const [why,names] of groups){const part=`; ${names.join(", ")}: ${why}`;if(text.length+part.length>maximumCharacters){left+=names.length;continue;}text+=part;}
 return left===0?text:`${text}; ${bilingual(`${left} more worker(s)`,`${left} weitere(r) Worker`)}`;
}
