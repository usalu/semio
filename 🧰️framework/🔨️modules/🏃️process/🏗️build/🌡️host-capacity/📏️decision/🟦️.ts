import {timingSafeEqual} from "node:crypto";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {resolveLanguageV1,type OsLanguageListV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

import {hostBackfillV1,type HostBackfillPolicyV1} from "../🪂️horizon/🟦️.ts";
import {observedTreeCreditsV1,observedTreeKeyV1,observedTreeTotalsV1,type ObservedTreeV1} from "./👁️observation/🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;

/** 🎚️ The authored constants of elastic reservations (`memory.elastic` of the schema). */
export type HostElasticPolicyV1=Readonly<{warmupMilliseconds:number;convergeMilliseconds:number;minimumObservations:number;marginMinimumMegabytes:number;riseFactor:number;riseWindowMilliseconds:number;curveKeepBasisPoints:number;regrowBasisPoints:number;classKeepBasisPoints:number;planPeakKeepBasisPoints:number}>;
/** 💤️ The authored safety net for a grant that outlives the work it funds (`memory.idle` of the schema). */
export type HostIdlePolicyV1=Readonly<{afterMilliseconds:number;childlessAfterMilliseconds:number;observedBasisPoints:number;releaseBasisPoints?:number;ownBusyBasisPoints?:number;keepMegabytes:number;keepBasisPoints:number;serviceKeepMegabytes?:number}>;
/** 🍽️ The authored release of a resident service after its build (`memory.serving` of the schema). */
export type HostServingPolicyV1=Readonly<{afterMilliseconds:number;keepMegabytes:number;keepBasisPoints:number}>;
/** 🧗️ The authored class preemption (`wait.classPreempt` of the schema). */
export type HostClassPreemptPolicyV1=Readonly<{afterMilliseconds:number;pauseMaximumMilliseconds:number;victimLimit:number}>;
/** 📚️ The authored policy of the measured-demand estimates: decay half-life, the quantile of the learned peaks and the margin on it, how many effective samples earn full trust, the bounds of the store, the bounds of a learned size and the active time under which a class counts as a quick, interactive rebuild. */
export type HostEstimatePolicyV1=Readonly<{halfLifeMilliseconds:number;quantileBasisPoints:number;marginBasisPoints:number;minimumSamples:number;maximumSamples:number;maximumClasses:number;minimumRatioBasisPoints:number;maximumRatioBasisPoints:number;minimumMegabytes:number;quickMilliseconds:number;maximumShareBasisPoints:number;fallbackCeilingMegabytes:number;defaultRampMilliseconds:number;maximumRampMilliseconds:number;phaseReferenceMegabytes:number;rebuildPriorMegabytes:number;rebuildShareBasisPoints:number;rebuildMinimumMegabytes?:number;nestedPlanFloorMegabytes?:number;installFloorMegabytes?:number;maximumPhaseMegabytes?:number;rebuildQuantileBasisPoints?:number;maximumRebuildSlots:number;quietReferenceMegabytes:number;quietMaximumMegabytes:number;quietMinimumMegabytes?:number;quietFollowUpMilliseconds:number;staleTrustBasisPoints?:number}>;
/** 🚉️ The land gates whose reservation is learned per gate: the compiler of the typecheck, the test files and the cargo build. */
export type HostGateV1="typecheck"|"tests"|"cargo";
/** 🌡️ The authored action kinds a job estimate is keyed by; identical to the worker pool vocabulary, never a build tool name. */
export type HostActionKindV1="test"|"check"|"generate"|"build"|"script"|"service";
/** 📐️ One kind's estimate: cores it keeps busy and megabytes it holds at its peak. */
export type HostResourceV1=Readonly<{cpu:number;megabytes:number}>;
/** 🧰️ The resources a target holds at its peak when it runs several workers of its own (end-to-end suites): a target whose name matches `pattern` is sized at least at `cpu` cores and `megabytes` per job, whatever kind the worker pool classifies it as (`Envelope` of the schema). */
export type HostEnvelopeV1=Readonly<{name:string;pattern:string;cpu:number;megabytes:number}>;
/** 🧢️ The most a class of runs may ever ask for (`Ceiling` of the schema): a declared bound on the class key that holds until the class measured enough runs to be capped by its own peaks. */
export type HostCeilingV1=Readonly<{name:string;pattern:string;megabytes:number}>;
/** 🧭️ How one operation sizes its request: `tasks` multiplies per-job estimates by the job count, `fixed` reserves one block; `minimumMegabytes` (fixed shape) is the least memory the operation starts with when its fixed block does not fit in full (see `HostRequestV1`); `forecast` lets a run of the operation hold only a small quiet reservation until work has to run (only where the tool gates its executors). */
export type HostOperationV1=Readonly<{name:string;shape:"tasks"|"fixed";kind?:HostActionKindV1;fixedMegabytes:number;cpu:number;priority:"background"|"batch"|"interactive"|"speculative"|"tooling";forecast?:boolean;prerequisite?:boolean;minimumMegabytes?:number;slotMegabytes?:number}>;
/** 📜️ The authored host capacity policy (`Policy` of the schema). */
export type HostCapacityPolicyV1=Readonly<{version:1;enabled:boolean;memory:Readonly<{unobserved?:Readonly<{afterMilliseconds:number;keepMegabytes:number;keepBasisPoints:number}>;floorBasisPoints:number;floorMinimumMegabytes:number;floorMaximumMegabytes:number;budgetBasisPoints:number;rampMilliseconds:number;maximumRamping:number;rampIdleAfterMilliseconds?:number;rampIdleObservedBasisPoints?:number;rampIdleKeepMegabytes?:number;rampIdleKeepBasisPoints?:number;settledAfterMilliseconds?:number;settledKeepBasisPoints?:number;retainedKeepMegabytes?:number;retainedKeepBasisPoints?:number;elastic?:HostElasticPolicyV1;childStartMegabytes?:number;rampLookaheadMilliseconds?:number;compressedReclaimBasisPoints?:number;pressureCharge?:Readonly<{compressedBasisPoints:number;swapBasisPoints:number;swapToleratedBasisPoints:number;backingBasisPoints?:number;maximumBasisPoints?:number}>;unitPeak?:Readonly<{marginBasisPoints:number}>;idle?:HostIdlePolicyV1;serving?:HostServingPolicyV1;maximumQuiet:number;quietSoftStopGrants:number}>;swap:Readonly<{ceilingBasisPoints:number;activeBasisPointsPerSecond:number;outBasisPointsPerSecond:number;shortBasisPoints:number}>;pressure:Readonly<{psiWarnPercent:number;psiCriticalPercent:number;availableWarnBasisPoints:number;availableCriticalBasisPoints:number;compressedWarnBasisPoints:number;compressedCriticalBasisPoints:number;swapWarnBasisPoints?:number;swapCriticalBasisPoints?:number;backingWarnBasisPoints?:number;backingCriticalBasisPoints?:number}>;load:Readonly<{perCoreCeiling:number;overrideAfterMilliseconds:number}>;files:Readonly<{ceilingBasisPoints:number}>;attaches:Readonly<{maximum:number}>;wait:Readonly<{pollMilliseconds:number;progressMilliseconds:number;heartbeatMilliseconds:number;staleMilliseconds:number;lockStaleMilliseconds:number;custodyLostMilliseconds:number;sampleMaximumAgeMilliseconds:number;maximumWaiters:number;maximumWaitersPerSession:number;maximumSpawnedWaiters:number;bypassMilliseconds:number;headOfLineMilliseconds?:number;interactiveAhead?:boolean;maximumBypasses:number;agingMilliseconds:number;lendAfterMilliseconds:number;jitterBasisPoints:number;deadlineInteractiveMilliseconds?:number;deadlineBatchMilliseconds?:number;deadlockMilliseconds?:number;unreachableMilliseconds?:number;nestedLeaseBasisPoints?:number;starvedMilliseconds?:number;farHeadBasisPoints?:number;farHeadMilliseconds?:number;backfillMarginBasisPoints?:number;backfillAllowanceMilliseconds?:number;backfillAssumedMilliseconds?:number;backfillFreezeMilliseconds?:number;backfill?:HostBackfillPolicyV1;heavyBasisPoints?:number;classPreempt?:HostClassPreemptPolicyV1;unreachableYieldMilliseconds?:number;strayGrantMilliseconds?:number;persistentOperations?:readonly string[]}>;kinds:Readonly<Record<HostActionKindV1,HostResourceV1>>;gates:Readonly<Record<HostGateV1,HostResourceV1>>;operations:readonly HostOperationV1[];estimates:HostEstimatePolicyV1;envelopes:readonly HostEnvelopeV1[];classCeilings:readonly HostCeilingV1[]}>;
/** 🖥️ One sample of the host (`Host` of the schema); every platform reduces to these fields, `null` marking a counter the platform does not offer, `counters:"partial"` marking a sample whose platform probe failed (pressure and swap unknown; unknown is never read as pressure, the free memory of the operating system decides): the machine-wide open file table (used and maximum) joins memory, swap and load. */
export type HostSampleV1=Readonly<{version:1;atMs:number;platform:"darwin"|"linux"|"win32";cores:number;totalMegabytes:number;availableMegabytes:number;pressure:"normal"|"warn"|"critical";swapUsedMegabytes:number|null;swapOutMegabytesPerSecond:number|null;load:number|null;openFiles:number|null;openFilesMaximum:number|null;attachedImages:number|null;compressedMegabytes?:number|null;wardenHeldSubjects?:number;unmanagedMegabytes?:number;counters?:"partial"}>;
/** 🎫️ What one operation asks for (`Request` of the schema); `label` names what it builds (the target of `repo run`), so the progress lines of others can say whom they stand behind; `minimumMegabytes` is the least memory a request that can run smaller still starts with: when its full reservation does not fit but the free memory covers this minimum it is admitted with what is free (`shrunk`), when this minimum can never fit the machine it is refused at once (`never`), and when nothing of ours runs and not even the minimum is free after `load.overrideAfterMilliseconds` it is refused (`starved`), because waiting for memory that no run of ours holds cannot help; `essential` (with `elastic`) marks the FIRST worker of a farm: it is admitted with its minimum jobs whatever the free memory and any soft stop say, as long as no grant of the same label, holder and session runs and no hard memory stop holds, because a farm without a child makes its parent run every owner itself, which is the largest process doing the slowest work; the floor applies to the additional children; `elastic` marks a supplementary request of a run that already holds a grant and goes on without it (the project farm): it is decided after every other request and never makes one wait; `envelopePerJobMegabytes` is the per-job memory a tool may use when it differs from the reserved `perJobMegabytes`; `rampMilliseconds` is how long the run needs to reach its peak (what its class learned, else the policy ramp) and `rampSlot` marks a reservation sized below the default, which may only ramp in a bounded number of slots at once; `quiet` marks the small forecast request of a run expected to execute nothing, which passes the queue barrier (within `memory.maximumQuiet` such grants) because it can starve nobody and is upgraded to its full request if work has to run. */
export type HostRequestV1=Readonly<{id:string;exclusiveKey?:string;operation:string;priority:"background"|"batch"|"interactive"|"lent"|"top"|"speculative"|"tooling";minimumJobs:number;preferredJobs:number;fixedMegabytes:number;perJobMegabytes:number;cpuPerJob:number;envelopePerJobMegabytes?:number;rampMilliseconds?:number;rampSlot?:boolean;quiet?:boolean;retainReservation?:boolean;elastic?:boolean;light?:boolean;essential?:boolean;prerequisite?:boolean;install?:boolean;minimumMegabytes?:number;floorMegabytes?:number;curveMegabytes?:number;unitPeakMegabytes?:number;queuedSinceMs?:number;expectedMilliseconds?:number;durationMilliseconds?:number;priorDurationMilliseconds?:number;label?:string;holder?:string;inherit?:string;pausable?:boolean}>;
/** ⏳️ A request in the queue (`Waiter` of the schema); `upgrade` marks the request of a held quiet grant to grow into its full request: it replaces the grant of the same id and keeps the queue position the run arrived with; `grow` (with `upgrade`) marks the request of a running grant admitted with fewer jobs than it asked for to grow its jobs now that memory freed up. */
export type HostWaiterV1=Readonly<{request:HostRequestV1;arrivedAtMs:number;pid:number;startMs:number;session?:string;weight?:number;upgrade?:boolean;grow?:boolean;rebuild?:string;unreachableSinceMs?:number;requester?:Readonly<{pid:number;startMs:number}>}>;
/** 🔐️ A live admission (`Grant` of the schema); `phase` is the phase the run is in once it reports phases; `quiet` marks a forecast grant that holds only the small reservation of a run expected to execute nothing, `arrivedAtMs` is the queue position it keeps for its upgrade and `upgradedAtMs` when it grew into its full request; `observedMegabytes` is what its process tree holds right now; `lentSinceMs` marks a grant whose process only waits in a queue (its reservation and cores are lent back to the ledger); `resumedAtMs` restarts the ramp when that process continues; `rampMilliseconds` is the time the grant counts its full reservation (the time its class needs to reach its peak) and `rampSlot` marks a shrunk reservation that occupies a ramp slot while it ramps; `grownAtMs` is when a grant admitted with fewer jobs than it asked for last grew its jobs; `wantedMegabytes` is what a graph plan asked for and was admitted below (its learned peak): the ledger books it in full so that nothing else is admitted into the gap while the plan grows. */
/** 🧱️ What the stand-in of a grant row the reader cannot read as a current grant says about it: the `format` the row carries (`null` when none), how it relates to `Protocol.grantFormat` (`unversioned` is a row of code older than format identities, `invalid` one of the current format that does not validate) and whether the megabytes it holds are the row's own. */
export type HostForeignGrantV1=Readonly<{format:number|null;relation:"older"|"newer"|"unversioned"|"invalid";declared:boolean}>;
/** 🌱️ The share of its reservation (basis points) at which a graph plan counts as growing: while a plan of one holder holds that much of its reservation, the same holder is granted no further graph plan, so a service never carries two plans that both grow past what the host can give.
 * @see ../🧪️tests/🌱️growing-holder/🟦️.ts */
export const GRAPH_PLAN_GROWING_BASIS_POINTS_V1=protocol.graphPlanGrowingBasisPoints;

/** ⏳️ How long past its ramp a retained graph-plan reservation is charged in full to everyone else for the memory it does not hold: a plan whose worker waits at the gate (swapped out, stopped for a growth) held gigabytes nobody could use for ever, and its own growth and every other request waited behind it (the deadlock of 08:45: -411 MB spare with 3.9 GB available). After the bound only a share of what the plan holds (`GRAPH_PLAN_RETAIN_UNREALIZED_BASIS_POINTS_V1`) stays charged as headroom for its growth.
 * @see ../🧪️tests/🧊️retained-bound/🟦️.ts */
export const GRAPH_PLAN_RETAIN_BOUND_MILLISECONDS_V1=protocol.graphPlanRetainBoundMilliseconds;
export const GRAPH_PLAN_RETAIN_UNREALIZED_BASIS_POINTS_V1=protocol.graphPlanRetainUnrealizedBasisPoints;

export type HostGrantV1=Readonly<{residentMegabytes?:number;exclusiveKey?:string;foreign?:HostForeignGrantV1;id:string;operation:string;jobs:number;cpu:number;reservedMegabytes:number;admittedAtMs:number;observedMegabytes:number|null;footprintUnknown?:true;observedTree?:ObservedTreeV1;pid:number;startMs:number;bootAtMs:number;session?:string;checkout?:string;lentSinceMs?:number;resumedAtMs?:number;handover?:HostHandoverV1;rampMilliseconds?:number;rampSlot?:boolean;quiet?:boolean;retainReservation?:boolean;priority?:"batch"|"interactive"|"lent"|"speculative";pausable?:boolean;heavy?:boolean;servingSinceMs?:number;arrivedAtMs?:number;upgradedAtMs?:number;grownAtMs?:number;wantedMegabytes?:number;admission?:HostAdmissionV1;expectedMilliseconds?:number;durationMilliseconds?:number;label?:string;holder?:string;nestedIn?:string;rebuildScope?:string;rebuildScopeMode?:"fixed-retained";revision?:number;plan?:HostPlanV1;processAttachmentMode?:"tree-with-attachments";attachments?:readonly Readonly<{pid:number;startMs:number;bootAtMs:number}>[];rebuildBookedAtMs?:number;phase?:"assembly"|"plan"|"rebuild"|"execution";curveMegabytes?:number;unitPeakMegabytes?:number;peakMegabytes?:number;observations?:number;deviationMegabytes?:number;riseMegabytes?:number;lowSinceMs?:number;childlessSinceMs?:number}>;
/** 📈️ `peakMegabytes`, `observations`, `deviationMegabytes`, `riseMegabytes`, `lowSinceMs` and `childlessSinceMs` are not part of the row on disk: the reader merges them from the sidecar `<id>.stats` (schema `GrantStats`). */
export type HostGrantStatsV1=Pick<HostGrantV1,"peakMegabytes"|"observations"|"deviationMegabytes"|"riseMegabytes"|"lowSinceMs"|"childlessSinceMs"|"observedTree">;
/** 🤝️ The offer a process makes while its grant waits for the command that replaces it: a one-time token and the identity (id and start time) of the offering process, so only its own replacement can take the grant over. */
export type HostHandoverV1=Readonly<{token:string;fromPid:number;fromStarted:string;offeredAtMs:number}>;
/** 🧾️ Why a request was admitted or kept waiting. */
export type HostReasonV1="occupied"|"fits"|"reduced"|"override"|"memory"|"swap"|"swap-activity"|"pressure-critical"|"pressure-warn"|"files"|"attaches"|"load"|"queue-order"|"ramp"|"quiet-limit"|"shrunk"|"never"|"growth-exceeds-host"|"starved"|"lent"|"session-cap"|"run-slots"|"warden-held"|"light-lane"|"lane-loan"|"backfilled";
/** ⚖️ The verdict for one request. */
export type HostAdmissionV1=Readonly<{reason:string;rule:"room"|"grow"|"rebuild"|"backfill"|"lent"|"lent-backfill"|"essential";availableMegabytes:number;spareMegabytes:number;ahead:number}>;
export type HostDecisionTraceV1=Readonly<{rule:HostAdmissionV1["rule"];spareMegabytes:number;ahead:number}>;
export type HostDecisionV1=Readonly<{id:string;verdict:"admit"|"wait";jobs:number;reservedMegabytes:number;reason:HostReasonV1;trace?:HostDecisionTraceV1}>;
/** 📊️ The whole evaluation: the derived headroom and one decision per waiter in service order. */
export type HostEvaluationV1=Readonly<{floorMegabytes:number;unrealizedMegabytes:number;headroomMegabytes:number;unmanagedMegabytes?:number;chargedMegabytes?:number;laneMegabytes?:number;binding:"available"|"budget";loadRoom:number|null;reachableMegabytes:number;decisions:readonly HostDecisionV1[]}>;
/** 🧩️ The tool-neutral resource envelope a build tool renders into its own flags. */
export type HostPlanV1=Readonly<{version:1;id:string;jobs:number;cpu:number;memoryMegabytes:number;fixedMegabytes:number;floorMegabytes:number}>;
/** 🏷️ Names of the closed definitions a value can be required to match. */
export type HostDefinitionV1="Reservation"|"Policy"|"Host"|"Request"|"RebuildRequest"|"RebuildRefusal"|"Requester"|"Waiter"|"Grant"|"GrantLadder"|"WaitProgress"|"GrantStats"|"GrantFormat"|"ForeignGrant"|"GrantOwner"|"Decision"|"Evaluation"|"Plan"|"GrantLiveness"|"Handover"|"HandoverFacts"|"Estimates"|"EstimateStore"|"Outcome"|"Estimate";

/** 🛂️ Requires a value to match one closed definition of the host capacity schema. */
export function requireHostCapacityV1<T>(definition:HostDefinitionV1,value:unknown):T{
 const errors=validateJsonSchemaSubset({definitions:schema.definitions,$ref:`#/definitions/${definition}`},value);
 if(errors.length)throw hostCapacityErrorV1("definitionRequired",{definition,detail:errors[0]!});
 return value as T;
}

/** 🔍️ Answers whether a value matches one closed definition without throwing. */
export function isHostCapacityV1(definition:HostDefinitionV1,value:unknown):boolean{
 return validateJsonSchemaSubset({definitions:schema.definitions,$ref:`#/definitions/${definition}`},value).length===0;
}

/** 🔖️ The format identity a grant row declares through its `<id>.format` sidecar (schema `GrantFormat`): `undefined` when the sidecar is missing or malformed, which is a row of code older than format identities. */
export function hostGrantFormatV1(sidecar:unknown):number|undefined{
 return isHostCapacityV1("GrantFormat",sidecar)?(sidecar as {format:number}).format:undefined;
}

/** 🚦️ The format a writer writes a grant in: the highest format the installed reader of this host is known to read (`grantFormat` of the sealed manifest of the installed binary), never above `sourceFormat` (the format of the code that writes) and never below `Protocol.oldestGrantFormat`; no manifest, an unreadable one or one without a whole `grantFormat` means the oldest supported format. A format therefore ships with the binary that reads it. A pure function that every language ports as written.
 * @see ../🧪️tests/🚦️format-rollout/🟦️.ts */
export function hostGrantWriteFormatV1(sourceFormat:number,manifest:unknown):number{
 const read=manifest!==null&&typeof manifest==="object"?(manifest as {grantFormat?:unknown}).grantFormat:undefined,installed=typeof read==="number"&&Number.isSafeInteger(read)&&read>=protocol.oldestGrantFormat?read:protocol.oldestGrantFormat;
 return Math.min(sourceFormat,installed);
}

/** 🔖️ Whether a row on disk is a grant of the format this code reads: its sidecar says `Protocol.grantFormat` and it validates as a `Grant`. Every other row is isolated by `foreignHostGrantV1`, never refused as a whole. */
export function isCurrentFormatHostGrantV1(value:unknown,format:number|undefined):boolean{
 return format===protocol.grantFormat&&isHostCapacityV1("Grant",value);
}

const wholeV1=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0;
const fieldV1=(row:unknown,key:string):unknown=>row!==null&&typeof row==="object"?(row as Record<string,unknown>)[key]:undefined;

/** 🪤️ The stand-in of a row that is not a current grant (another format, an unreadable shape, a field of the wrong type, a newer format): the reservation its owner (pid and start time) holds, counted at the megabytes the row declares or, when it declares none that is a whole number from 0 to the memory of the machine, at `Protocol.foreignGrantFallbackMegabytes`, and with no more cores than `Protocol.maximumJobs`, so no unreadable row blocks or opens the gate; what its process tree holds right now is taken from its `stats` sidecar, else from the row, when it is such a number too, because that memory is missing from the free memory already and would else be charged twice; it is released when the owner ends (the reader decides that). A row that carries no owner is `pid` 0. Pure: the same row always gives the same stand-in. */
export function foreignHostGrantV1(facts:Readonly<{id:string;value:unknown;format:number|undefined;modifiedAtMs:number;machineMegabytes:number;stats?:unknown}>):HostGrantV1{
 const{id,value,format}=facts,seen=[fieldV1(fieldV1(facts.stats,"observedTree"),"megabytes"),fieldV1(value,"observedMegabytes")].find((held):held is number=>wholeV1(held)&&held<=facts.machineMegabytes)??null,pid=fieldV1(value,"pid"),start=fieldV1(value,"startMs"),boot=fieldV1(value,"bootAtMs"),admitted=fieldV1(value,"admittedAtMs"),operation=fieldV1(value,"operation"),declared=fieldV1(value,"reservedMegabytes"),jobs=fieldV1(value,"jobs"),cpu=fieldV1(value,"cpu");
 const readable=wholeV1(declared)&&declared<=facts.machineMegabytes,known=format!==undefined&&wholeV1(format)&&format>0?format:null,relation=known===null?"unversioned":known<protocol.grantFormat?"older":known>protocol.grantFormat?"newer":"invalid";
 return Object.freeze({id,operation:typeof operation==="string"&&new RegExp(schema.definitions.Grant.properties.operation.pattern,"u").test(operation)?operation:"foreign",jobs:wholeV1(jobs)&&jobs>=1&&jobs<=protocol.maximumJobs?jobs:1,cpu:wholeV1(cpu)&&cpu>=1&&cpu<=protocol.maximumJobs?cpu:1,reservedMegabytes:readable?declared as number:protocol.foreignGrantFallbackMegabytes,admittedAtMs:wholeV1(admitted)?admitted:Math.floor(facts.modifiedAtMs),observedMegabytes:seen,pid:wholeV1(pid)&&pid>=1?pid:0,startMs:wholeV1(start)&&start>=1?start:0,bootAtMs:wholeV1(boot)?boot:0,foreign:Object.freeze({format:known,relation,declared:readable})});
}

/** ✂️ The command line of a holder shortened for an announcement so that no argument can leak a secret: the name of the executable and, when one is among its arguments before any inline program, the path of the script it runs, relative to the repository or to the home directory, else its name alone; `?` for an unknown command. Pure.
 * @see ../🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json */
export function describeHostHolderCommandV1(command:string,repository:string,home:string):string{
 const tokens=command.match(/"[^"]*"|'[^']*'|[^\s]+/gu)?.map(token=>token.replace(/^["']|["']$/gu,"").replaceAll("\\","/"))??[];
 const base=(path:string)=>path.split("/").at(-1)??"",program=base(tokens[0]??"")||"?";
 const launcher=program.toLowerCase().replace(/\.exe$/u,"");
 if(!/^(?:bun|node|nodejs|python(?:[0-9.]+)?|sh|bash|zsh|powershell|pwsh)$/u.test(launcher))return program;
 let prefixAllowed=true;
 for(const token of tokens.slice(1)){
  if(prefixAllowed&&(token==="-I"&&launcher.startsWith("python")||token==="run"&&launcher==="bun")){prefixAllowed=false;continue;}
  if(token.startsWith("-")||token.includes("=")||token.includes("://")||! /\.(?:[cm]?[jt]sx?|py|sh|ps1)$/iu.test(token))break;
  for(const [root,prefix] of [[repository,""],[home,"~/"]]){const normalized=root!.replaceAll("\\","/").replace(/\/+$/u,"");if(normalized&&token.startsWith(normalized+"/"))return program+" "+prefix+token.slice(normalized.length+1);}
  return program+" "+(/^(?:\/|[A-Za-z]:\/)/u.test(token)?base(token):token);
 }
 return program;
}

/** 🗣️ The words for how a stand-in relates to this reader and for where its megabytes come from, in `language` (see `foreignRelations` and `foreignBases` of the messages). */
export function describeForeignHostGrantV1(language:"en"|"de",foreign:HostForeignGrantV1):Readonly<{relation:string;basis:string}>{
 const messages=schema.definitions.Messages.const[language];
 return Object.freeze({relation:fillHostCapacityV1(messages.foreignRelations[foreign.relation],{format:foreign.format??"none",current:protocol.grantFormat}),basis:messages.foreignBases[foreign.declared?"declared":"assumed"]});
}

/** 📕️ Closed liveness facts shared by ordinary accounting and inherited admission. */
export type HostGrantLivenessV1=Readonly<{grant:HostGrantV1;expectedId:string;pidAlive:boolean;startSeen?:boolean;nowMs:number;bootAtMs:number;modifiedAtMs:number}>;

/** 🚀️ Requires the same live instance, boot and heartbeat before a grant can carry admission. */
export function isCurrentHostGrantV1(value:unknown,policy:HostCapacityPolicyV1):boolean{
 if(!isHostCapacityV1("GrantLiveness",value))return false;
 const facts=value as HostGrantLivenessV1;
 return facts.pidAlive&&facts.grant.id===facts.expectedId&&(facts.startSeen===true||Math.abs(facts.grant.bootAtMs-facts.bootAtMs)<=schema.definitions.Protocol.const.bootToleranceMilliseconds)&&facts.nowMs-facts.modifiedAtMs<=policy.wait.staleMilliseconds;
}

/** ⚓️ The boot instant of this boot, written once beside the grants: `bootAtMs` (the wall clock minus the uptime at the first reader, to the second) and the uptime of that reader. */
export type HostBootAnchorV1=Readonly<{bootAtMs:number;uptimeMs:number;bootSession?:string}>;

/** 🕰️ Decides the anchor of the boot a process runs in. The instant a grant carries must not follow the wall clock (a step of the clock moves `now - uptime` and made every running grant look like a grant of another boot), so an anchor of this boot stays as it is. With a readable boot session identity (`readBootSessionV1`) the anchor is of this boot exactly when it names it, however close two reboots are; without one an anchor taken at an uptime not later than ours stays, and one taken later (the uptime ran backwards) is replaced. Pure.
 * @see ../🧪️tests/⚓️boot-anchor/reconcile.json */
export function hostBootAnchorV1(anchor:HostBootAnchorV1|undefined,wallMs:number,uptimeMs:number,bootSession?:string):HostBootAnchorV1{
 if(anchor!==undefined&&(bootSession===undefined?uptimeMs>=anchor.uptimeMs:anchor.bootSession===bootSession))return anchor;
 return Object.freeze({bootAtMs:Math.round((wallMs-uptimeMs)/1000)*1000,uptimeMs,...bootSession===undefined?{}:{bootSession}});
}

/** 🛑️ Why a grant offered by a replaced command cannot be taken over. */
export type HostHandoverRefusalV1="gone"|"token"|"expired"|"identity"|"operation";
/** 🏭️ What a process knows when it is offered the grant of the command it replaces: the grant row it read (null when gone), whether that row is a current live grant, the offered text of its environment (`<id>.<token>`), the operation it asks for, the identity of its parent process and the clock. */
export type HostHandoverFactsV1=Readonly<{grant:HostGrantV1|null;grantCurrent:boolean;offered:string;operation:string;parent:Readonly<{pid:number;started:string}>|null;nowMs:number}>;
/** ☁️ The verdict on one offer: take the grant over or the first closed reason it is refused. */
export type HostHandoverVerdictV1=Readonly<{adopt:true;id:string}>|Readonly<{adopt:false;reason:HostHandoverRefusalV1}>;

/** ⚙️ Decides whether the offered grant may pass to this process: the offer must be well formed and name a current grant carrying exactly that one-time token, be younger than the declared bound, have been made by this process's own parent (id and start time, which a recycled id cannot fake) and be for the same operation; the first failing check names the reason, so an unrelated process never receives a grant. */
export function decideHostHandoverV1(facts:HostHandoverFactsV1):HostHandoverVerdictV1{
 const protocol=schema.definitions.Protocol.const,match=new RegExp(`^(${schema.definitions.Grant.properties.id.pattern.slice(1,-1)})\\.(${schema.definitions.Handover.properties.token.pattern.slice(1,-1)})$`,"u").exec(facts.offered);
 if(!match)return{adopt:false,reason:"token"};
 const grant=facts.grant,id=match[1]!,token=match[2]!;
 if(grant===null||!facts.grantCurrent||grant.id!==id)return{adopt:false,reason:"gone"};
 const offer=grant.handover,left=Buffer.from(token),right=Buffer.from(offer?.token??"");
 if(offer===undefined||left.length!==right.length||!timingSafeEqual(left,right))return{adopt:false,reason:"token"};
 if(facts.nowMs-offer.offeredAtMs>protocol.handoverMaximumAgeMilliseconds)return{adopt:false,reason:"expired"};
 if(facts.parent===null||facts.parent.pid!==offer.fromPid||facts.parent.started!==offer.fromStarted||grant.pid!==offer.fromPid)return{adopt:false,reason:"identity"};
 if(grant.operation!==facts.operation)return{adopt:false,reason:"operation"};
 return{adopt:true,id};
}

/** 💬️ Names a handover refusal in the chosen language. */
export function describeHostHandoverRefusalV1(language:"en"|"de",reason:HostHandoverRefusalV1):string{
 return schema.definitions.Messages.const[language].handoverReasons[reason];
}

/** 🧎️ Whether the head of the line yields its reservation: it has been unreachable (its least need exceeded everything the host could give out) for at least `wait.unreachableYieldMilliseconds`, as the waiting process persisted in `unreachableSinceMs`. A head that was never unreachable, or not for long enough, keeps the line until it ages. A pure function that every language ports as written.
 * @see ../🧪️tests/🚧️unreachable-head/🟦️.ts */
export function hostHeadYieldsV1(policy:HostCapacityPolicyV1,waiter:Pick<HostWaiterV1,"unreachableSinceMs">,nowMs:number):boolean{
 return waiter.unreachableSinceMs!==undefined&&policy.wait.unreachableYieldMilliseconds!==undefined&&nowMs-waiter.unreachableSinceMs>=policy.wait.unreachableYieldMilliseconds;
}

/** 📖️ Reads the authored policy and refuses anything the closed schema or its ordering rules reject. */
export function readHostCapacityPolicyV1(value:unknown):HostCapacityPolicyV1{
 const policy=requireHostCapacityV1<HostCapacityPolicyV1>("Policy",value);
 if(policy.memory.floorMinimumMegabytes>policy.memory.floorMaximumMegabytes)throw hostCapacityErrorV1("floorOrder");
 if(policy.pressure.psiWarnPercent>policy.pressure.psiCriticalPercent||policy.pressure.availableCriticalBasisPoints>policy.pressure.availableWarnBasisPoints||policy.pressure.compressedWarnBasisPoints>policy.pressure.compressedCriticalBasisPoints)throw hostCapacityErrorV1("pressureOrder");
 return policy;
}

/** 🛋️ The memory kept for the interactive apps of the host (the editor, the assistant and its helpers, the terminal): a share of its memory between the authored bounds (`interactiveReserve*` of the memory policy, 0 where the policy declares none), never above what the host has. Admission divides only what is left of the machine beside it, so reservations are sized against the total memory minus everything that is not granted, never below this reserve. */
export function hostInteractiveReserveMegabytesV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">):number{
 const memory=policy.memory as typeof policy.memory&Partial<Record<"interactiveReserveBasisPoints"|"interactiveReserveMinimumMegabytes"|"interactiveReserveMaximumMegabytes",number>>;
 if(memory.interactiveReserveBasisPoints===undefined)return 0;
 const share=Math.floor(host.totalMegabytes*memory.interactiveReserveBasisPoints/10000);
 return Math.min(host.totalMegabytes,Math.max(memory.interactiveReserveMinimumMegabytes??0,Math.min(memory.interactiveReserveMaximumMegabytes??host.totalMegabytes,share)));
}

/** 🎰️ How many grants of the operations that declare `slotMegabytes` the host admits at once: the memory above the floor within the budget divided by the slot size of the operation, at least one, so the cap follows the memory of the host (a 16384 MB host with 6144 MB slots: 2) and never a list of hosts; `undefined` for an operation without a slot size.
 * @see ../🧪️tests/🎰️run-slots/🟦️.ts */
export function hostRunSlotsV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">,operation:string):number|undefined{
 const slot=policy.operations.find(row=>row.name===operation)?.slotMegabytes;
 return slot===undefined?undefined:Math.max(1,Math.floor(hostRunRoomMegabytesV1(policy,host)/slot));
}

/** 🎰️ The memory above the floor within the budget that the slotted runs of a host share (the dividend of {@link hostRunSlotsV1}); a further run is also held back when the footprints the held runs show (their observed memory, never less than their reservation) plus one slot exceed it, so trees that grow past their slot stop the next admission before the host swaps.
 * @see ../🧪️tests/🎰️run-slots/🟦️.ts */
export const hostRunRoomMegabytesV1=(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">):number=>Math.floor(Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host))*policy.memory.budgetBasisPoints/10000);

/** 🔒️ The most memory one agent session may hold charged at once (what its grants are booked at in the decision: the reservation while a grant ramps up, what it measurably holds after, so a session whose grants reserved far more than they use is not held at its reservations) (`sessionCapBasisPoints` of the host memory, undefined where the policy declares none): a further request of a session that already holds reservations waits (reason `session-cap`) while the reservations it holds plus its least need would pass the cap; a session that holds nothing is always served, so a single large request still runs. A request that has waited `wait.agingMilliseconds` is starving and no longer judged by the cap: it heads the line (see `orderHostWaitersV1`) and, when memory alone holds it back, becomes the barrier that drains the others, so the cap shapes sharing but never starves a request. The cap shares the host between agent sessions, so it binds only while a second agent session holds a grant or waits: alone on a host (a fleet worker, whose sidecar, ready stage and graph reads are one session) a request is judged by memory alone, otherwise the graph read of a command waits for ever behind the grants of that same command (g1-m10, 25,300 s).
 * @see hostInteractiveReserveMegabytesV1
 * @see ../🧪️tests/🛋️reserve/🟦️.ts */
export function hostSessionCapMegabytesV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">):number|undefined{
 const basis=(policy.memory as typeof policy.memory&{sessionCapBasisPoints?:number}).sessionCapBasisPoints;
 return basis===undefined?undefined:Math.floor(host.totalMegabytes*basis/10000);
}

/** 🧱️ The free-memory floor of one host: a share of its memory between the authored bounds, never above what the host has. */
export function hostFloorMegabytesV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">):number{
 const share=Math.floor(host.totalMegabytes*policy.memory.floorBasisPoints/10000);
 return Math.min(host.totalMegabytes,Math.max(policy.memory.floorMinimumMegabytes,Math.min(policy.memory.floorMaximumMegabytes,share)));
}

/** 🪫️ How long a request that cannot be served waits at the most, whoever holds the memory: past it a request that can never fit this host (its least need exceeds the memory above the floor within the budget; a feasible request is never refused, it waits on with progress and, once patient, reserves the memory freed by finishing grants against later requests, even when foreign memory keeps it from draining; with nothing of ours running a later request may still start one at a time) and fits no shrink is refused with the reason `starved` and a named error, so the stage that asked fails and retries instead of waiting for ever; unbounded only for a policy without the field.
 * @see decideHostCapacityV1 */
export function hostStarvedMillisecondsV1(policy:HostCapacityPolicyV1):number{
 return policy.wait.starvedMilliseconds??Infinity;
}

/** ⏱️ How long a request of this priority waits for memory before its deadline rules apply (an interactive request sooner than a batch one); no deadline is configured for a policy without the fields, so the wait is then unbounded as it was.
 * @see decideHostCapacityV1 */
export function hostWaitDeadlineMillisecondsV1(policy:HostCapacityPolicyV1,priority:HostRequestV1["priority"]):number{
 return (priority==="batch"||priority==="background"||priority==="speculative"?policy.wait.deadlineBatchMilliseconds:policy.wait.deadlineInteractiveMilliseconds)??Infinity;
}

/** ⛓️ The label of a request that grows the work of the grant `parent`: the parent is carried in the label so that no record of the ledger changes its format and every reader of the ledger, old or new, can verify every record. */
export const hostGrowthLabelV1=(parent:string):string=>`unit-growth:${parent}`;

/** ⛓️ The grant a growth label names, `undefined` for any other label. */
export function hostGrowthParentV1(label:string|undefined):string|undefined{
 return label?.startsWith("unit-growth:")===true?label.slice(12):undefined;
}

/** ⛓️ The live grant a request grows the work of (the parent its label names, a grant that runs on this machine and is not lent): `undefined` for every request that starts new work. A growth is served before every request that starts new work, because the memory its parent holds is returned only once the parent finishes, and no cap, line or barrier of the new work holds it back.
 * @see ../⛓️hold-and-wait/🟦️.ts */
export function hostGrowthOfV1(ledger:readonly Pick<HostGrantV1,"id"|"lentSinceMs">[],waiter:Pick<HostWaiterV1,"request">):string|undefined{
 const parent=hostGrowthParentV1(waiter.request.label);
 return parent!==undefined&&ledger.some(grant=>grant.id===parent&&grant.lentSinceMs===undefined)?parent:undefined;
}

/** 📈️ Whether a waiter is the measured growth of a graph plan: the upgrade or growth request of a graph-plan grant whose tree is already observed holding memory, so what it asks is a measurement and not a forecast. It is served before the new quiet requests of the queue, and while it waits for memory that can drain, no new quiet request starts.
 * @see ../🧪️tests/📈️plan-growth-priority/🟦️.ts */
export function hostMeasuredPlanGrowthV1(ledger:readonly Partial<Pick<HostGrantV1,"id"|"operation"|"observedMegabytes">>[],waiter:Pick<HostWaiterV1,"request"|"upgrade"|"grow">):boolean{
 return (waiter.upgrade===true||waiter.grow===true)&&waiter.request.operation==="graph-plan"&&ledger.some(grant=>grant.id===waiter.request.id&&grant.operation==="graph-plan"&&(grant.observedMegabytes??0)>0);
}

/** 🎚️ The one priority model of the machine: the place of a class in the service order (`top` before `interactive` before `agent` and `batch`, which share a place, before `background`, before the `lent` class of another machine); the build scheduler ranks its job classes with the same table, so a class means the same in both queues. Unknown classes serve last. */
export function hostPriorityOrderV1(name:string):number{
 const order=protocol.priorityOrder as Readonly<Record<string,number>>;
 return order[name]??Math.max(...Object.values(order))+1;
}

/** 🫥️ What the schema declares for one priority class: the classes a waiting request holds back, whether its wait raises the queue barrier, whether it may head the line. */
export type HostClassRuleV1=Readonly<{holdsBack:readonly string[];raisesBarrier:boolean;headsLine:boolean;outranksLine?:boolean}>;
/** 🫥️ The declared place of a priority class in the queue (`Protocol.classes` of the schema): which classes a waiting request of the class holds back (it reserves the memory it needs against them, so the work of those classes never takes the room it waits for), whether its wait raises the queue barrier behind it and whether it may head the line. A class the table does not name holds nothing back, raises no barrier and never heads the line. The `background` class (tooling a machine publishes for itself, work nobody waits for) holds back only `speculative`: it never blocks the `lent` class, which is the work of the fleet, so an idle worker keeps taking remote actions while its own publication waits for memory; a publication a user command waits for is requested as `tooling`: served with `interactive` before `batch`, it `outranksLine` (the queue never holds it behind the older head of the line or the reservation of that head, which only protects a request of an ordinary class: a large waiting build cannot starve the delivery of the tooling every machine of the fleet runs), while its own wait still raises the barrier that drains the rest toward it and holds back `speculative` and `lent`.
 * @see ../🧪️tests/🫥️background-class/🐍️.py */
export function hostClassRuleV1(priority:string):HostClassRuleV1{
 return (protocol.classes as Readonly<Record<string,HostClassRuleV1>>)[priority]??Object.freeze({holdsBack:Object.freeze([]),raisesBarrier:false,headsLine:false});
}

/** 📌️ The waiters with the priority `top` of every one whose id, session, label or inherited job token a top mark names (`repo scheduler prioritize`); the others as they are. A `top` waiter is served before every other class, ages no one past it and, while it waits for memory, is overtaken only by the growth bookings of running work. */
export function applyHostTopMarksV1(waiters:readonly HostWaiterV1[],marks:readonly string[]):HostWaiterV1[]{
 if(marks.length===0)return[...waiters];
 const named=new Set(marks);
 return waiters.map(waiter=>waiter.request.priority!=="lent"&&(named.has(waiter.request.id)||waiter.session!==undefined&&named.has(waiter.session)||waiter.request.label!==undefined&&named.has(waiter.request.label)||waiter.request.inherit!==undefined&&named.has(waiter.request.inherit))?Object.freeze({...waiter,request:Object.freeze({...waiter.request,priority:"top" as const})}):waiter);
}

/** 🧾️ The decision trace a grant carries: the reason and rule of the admitting decision with the sample it saw (the memory available, the room left after it, the waiters ordered before it), so an admission can be replayed from its grant file. Pure.
 * @see ../🧪️tests/🧾️grant-record */
export const hostAdmissionOfV1=(reason:string,trace:HostDecisionTraceV1,availableMegabytes:number):HostAdmissionV1=>Object.freeze({reason,rule:trace.rule,availableMegabytes:Math.max(0,Math.floor(availableMegabytes)),spareMegabytes:trace.spareMegabytes,ahead:trace.ahead});

/** 🚧️ What the host could ever give tracked work at most, whatever is free at this moment and whatever the running grants alone could cover: the total minus the free-memory floor minus the unmanaged resident footprint (the larger of what the host measures of other programs, Claude, fseventsd and the replica, and the interactive reserve), as far as the memory budget allows. A measured plan growth above it can never be granted: the plan has to shrink (verdict `growth-exceeds-host`).
 * @see ../🧪️tests/🚧️growth-barrier/🟦️.ts */
export function hostGrowthReachMegabytesV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes"|"unmanagedMegabytes">):number{
 const floor=hostFloorMegabytesV1(policy,host),unmanaged=Math.max(host.unmanagedMegabytes??0,hostInteractiveReserveMegabytesV1(policy,host));
 return Math.floor(Math.max(0,host.totalMegabytes-floor-unmanaged)*policy.memory.budgetBasisPoints/10000);
}

/** 🖥️ Whether a waiter is the request of a user-facing interactive service (the preview of a dev server): it is served ahead of every batch request, however long they waited and however much they promoted themselves by aging, never waits behind the head of the line or a barrier, and may use the memory the interactive reserve keeps back, because the reserve exists for exactly this work.
 * @see ../🧪️tests/🖥️service-first/🟦️.ts */
export function hostServiceWaiterV1(waiter:Pick<HostWaiterV1,"request">):boolean{
 return waiter.request.operation==="interactive-service"&&waiter.request.priority==="interactive";
}

/** 🔢️ Orders waiters for service: interactive before batch and the lent class of another machine after everything (grow and elastic requests after every other request, and interactive before batch among themselves), then, within one class, the starving waiters (`starving`: waited past `wait.agingMilliseconds`) before the others and among themselves by arrival, so the oldest request is always the head of the line and a large request cannot be overtaken for ever by the smaller requests of lighter sessions, then the agent session holding the least charged memory per unit of budget weight (the `ledger` rows carry what each grant is charged; weighted fair share between sessions; waiters without a session count as holding nothing), then by arrival, then by id; grow requests of running grants and elastic requests come after every other request, except the growth of a grant that retains its reservation (a graph plan whose worker stands still until the growth is answered holds gigabytes nobody else can use: it is served by its priority and arrival instead of starving behind every new request, as measured: 256 MB wanted, 2.1 GB spare, 8 minutes behind three 1536 MB requests), and it never queues behind the new requests of its own process (`pid`): it takes the rank of the best of them and the earliest of its own first queue time (`queuedSinceMs`) and their arrivals, so a running plan is not asked again at the back of a queue its own process filled meanwhile.
 * @see decideHostCapacityV1 */
export function orderHostWaitersV1(waiters:readonly HostWaiterV1[],ledger:readonly (Pick<HostGrantV1,"session"|"reservedMegabytes">&Partial<Pick<HostGrantV1,"id"|"operation"|"observedMegabytes">>)[]=[],starving:(waiter:HostWaiterV1)=>boolean=()=>false):HostWaiterV1[]{
 const rank=(waiter:HostWaiterV1)=>hostServiceWaiterV1(waiter)?hostPriorityOrderV1("top")-1:(waiter.grow===true&&waiter.request.retainReservation!==true||waiter.request.elastic===true?2:0)+hostPriorityOrderV1(waiter.request.priority)-1,held=(waiter:HostWaiterV1)=>waiter.session===undefined?0:ledger.reduce((sum,grant)=>sum+(grant.session===waiter.session?grant.reservedMegabytes:0),0),weight=(waiter:HostWaiterV1)=>waiter.weight??1;
 const retained=(waiter:HostWaiterV1)=>waiter.grow===true&&waiter.request.retainReservation===true,newer=(waiter:HostWaiterV1)=>waiters.filter(other=>other!==waiter&&other.pid===waiter.pid&&other.grow!==true&&other.upgrade!==true&&other.request.elastic!==true);
 const measured=(waiter:HostWaiterV1)=>hostMeasuredPlanGrowthV1(ledger,waiter),quietRanks=waiters.filter(other=>other.request.quiet===true&&other.upgrade!==true&&other.grow!==true).map(rank);
 const keys=new Map(waiters.map(waiter=>{const mine=retained(waiter)?newer(waiter):[];return [waiter,{tier:measured(waiter)?0:1,rank:Math.min(rank(waiter),...mine.map(rank),...measured(waiter)?quietRanks:[]),arrival:Math.min(retained(waiter)?waiter.request.queuedSinceMs??waiter.arrivedAtMs:waiter.arrivedAtMs,waiter.arrivedAtMs,...mine.map(other=>other.arrivedAtMs))-(mine.length>0?1:0)}] as const;}));
 return [...waiters].sort((left,right)=>{
  const hungry=starving(left),other=starving(right),a=keys.get(left)!,b=keys.get(right)!;
  return a.rank-b.rank||a.tier-b.tier||(hungry===other?0:hungry?-1:1)||(hungry?0:held(left)*weight(right)-held(right)*weight(left))||a.arrival-b.arrival||(left.request.id<right.request.id?-1:left.request.id>right.request.id?1:0);
 });
}

/** 🌋️ Whether the host is under memory pressure now: pressure above normal or the swap stop; a run measured in such a state does not teach the estimates. */
export function hostUnderPressureV1(policy:HostCapacityPolicyV1,host:HostSampleV1):boolean{
 return host.pressure!=="normal"||hostSwapStopV1(policy,host)!==undefined;
}
/** 🚧️ Names what holds every admission back without being a hard stop: raised memory pressure, an open file table above its ceiling share; undefined when none applies. These can be waited out, and are overridden only when nothing of ours is running. */
export function softHostReasonV1(policy:HostCapacityPolicyV1,host:HostSampleV1):"pressure-warn"|"files"|"attaches"|undefined{
 if(host.pressure==="warn")return "pressure-warn";
 if(host.openFiles!==null&&host.openFilesMaximum!==null&&host.openFiles*10000>host.openFilesMaximum*policy.files.ceilingBasisPoints)return "files";
 if(host.attachedImages!==null&&host.attachedImages>=policy.attaches.maximum)return "attaches";
 return undefined;
}

/** 🤲️ What one request of a holder was lent: the holder, the megabytes per job and fixed block the request would have been charged, and the megabytes the holder keeps for itself. */
export type HostLendV1=Readonly<{holder:string;fixedMegabytes:number;perJobMegabytes:number;keptMegabytes:number}>;
/** 👁️ The world the decision reads once holders lend: the ledger with the charge of every ramping holder reduced by what its children are charged, the requests that are not lent, the lent requests priced at nothing and capped at the jobs the holder can lend, and what each lent request is worth. */
export type HostLentViewV1=Readonly<{ledger:readonly HostGrantV1[];waiters:readonly HostWaiterV1[];lentWaiters:readonly HostWaiterV1[];lent:ReadonlyMap<string,HostLendV1>}>;

/** 🔒️ Keeps an exact reservation or a delayed graph slice's full grant through settlement. */
export function retainsHostReservationV1(grant:Pick<HostGrantV1,"operation"|"quiet"|"retainReservation"|"footprintUnknown">):boolean{
 return grant.quiet!==true&&(grant.retainReservation===true||grant.footprintUnknown===true||grant.operation==="graph-plan");
}

/** 🤲️ Lets a grant that is still ramping up to its reservation lend the unused part of it to the elastic requests that name it (`holder`), the workers of its own run: pure preprocessing of the view, so the decision itself is unchanged and its SQLite oracle stays valid on every view. The holder keeps the larger of what its own tree holds (its observation without its children's) and `Protocol.lendKeepBasisPoints` of its reservation; it lends at most its unrealized part (the reservation less what its tree holds) and at most the reservation less that keep and less what its children are already charged; a request is lent whole jobs only, in arrival order, as many as fit (at least its minimum jobs, else it takes the ordinary path and is charged to the host as any request); a lent request costs the host nothing, since its memory comes out of the reservation the host admitted already, and the holder is charged what its children are charged less, so the sum stays the holder's reservation and the memory used above the reservations does not grow. A holder that no longer ramps, is lent out, quiet or itself a child lends nothing. Without a request that names a holder and without a grant that names one the view is the input.
 * @see ../🧪️tests/🤲️lend/🐍️oracle/🐍️.py */
export function lendHostHoldersV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):HostLentViewV1{
 const keep=protocol.lendKeepBasisPoints,ramping=(grant:HostGrantV1)=>nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(grant.rampMilliseconds??policy.memory.rampMilliseconds);
 const active=ledger.filter(grant=>grant.lentSinceMs===undefined),holders=new Map(active.filter(grant=>grant.holder===undefined&&grant.quiet!==true&&!retainsHostReservationV1(grant)&&ramping(grant)).map(grant=>[grant.id,grant])),children=new Map<string,HostGrantV1[]>();
 for(const grant of active)if(grant.holder!==undefined&&holders.has(grant.holder))(children.get(grant.holder)??children.set(grant.holder,[]).get(grant.holder)!).push(grant);
 const named=waiters.filter(waiter=>waiter.request.holder!==undefined&&holders.has(waiter.request.holder)&&waiter.request.elastic===true&&waiter.upgrade!==true&&waiter.grow!==true);
 if(children.size===0&&named.length===0)return Object.freeze({ledger,waiters,lentWaiters:Object.freeze([]),lent:new Map()});
 const room=new Map<string,Readonly<{keptMegabytes:number;remaining:number}>>(),charged=new Map<string,number>();
 for(const id of new Set([...children.keys(),...named.map(waiter=>waiter.request.holder!)])){
  const holder=holders.get(id)!,kids=children.get(id)??[],held=kids.reduce((sum,grant)=>sum+grant.reservedMegabytes,0),seen=kids.reduce((sum,grant)=>sum+(grant.observedMegabytes??0),0),own=holder.observedMegabytes===null?0:Math.max(0,holder.observedMegabytes-seen);
  const kept=Math.max(own,Math.floor(holder.reservedMegabytes*keep/10000)),unrealized=Math.max(0,keptHostMegabytesV1(policy,holder,nowMs)-(holder.observedMegabytes??0));
  room.set(id,Object.freeze({keptMegabytes:kept,remaining:Math.max(0,Math.min(holder.reservedMegabytes-kept-held,unrealized-held))}));charged.set(id,held);
 }
 const lent=new Map<string,HostLendV1>(),priced=new Map<string,HostWaiterV1>();
 for(const waiter of [...named].sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs||(left.request.id<right.request.id?-1:left.request.id>right.request.id?1:0))){
  const request=waiter.request,id=request.holder!,state=room.get(id)!;
  let jobs=0;for(let candidate=request.preferredJobs;candidate>=request.minimumJobs;candidate--)if(request.fixedMegabytes+candidate*request.perJobMegabytes<=state.remaining){jobs=candidate;break;}
  if(jobs===0)continue;
  room.set(id,Object.freeze({...state,remaining:state.remaining-request.fixedMegabytes-jobs*request.perJobMegabytes}));
  lent.set(request.id,Object.freeze({holder:id,fixedMegabytes:request.fixedMegabytes,perJobMegabytes:request.perJobMegabytes,keptMegabytes:state.keptMegabytes}));
  priced.set(request.id,Object.freeze({...waiter,request:Object.freeze({...request,preferredJobs:jobs,fixedMegabytes:0,perJobMegabytes:0})}));
 }
 return Object.freeze({
  ledger:Object.freeze(ledger.map(grant=>charged.has(grant.id)?Object.freeze({...grant,reservedMegabytes:Math.max(0,grant.reservedMegabytes-charged.get(grant.id)!)}):grant)),
  waiters:Object.freeze(waiters.filter(waiter=>!priced.has(waiter.request.id))),
  lentWaiters:Object.freeze(waiters.filter(waiter=>priced.has(waiter.request.id)).map(waiter=>priced.get(waiter.request.id)!)),
  lent,
 });
}

/** 💤️ What the ledger charges a grant that outlives the work it funds, the broker's safety net: a grant whose tree held less than `memory.idle.observedBasisPoints` of its reservation without interruption for `memory.idle.afterMilliseconds` (`childlessAfterMilliseconds` when its process also had no live child and nothing attached: no job, no compiler under it) is charged the larger of `keepMegabytes` and `keepBasisPoints` of what it measurably holds, never more than it reserved. A parent that kept its grant after its children died (a `repo run` of five jobs holding 5382 MB at 284 MB for hours) then funds other requests instead of stalling every build of the host. `undefined` where it does not apply: no policy, no clock written by the holder (an older holder, a grant not yet observed low), a graph plan, farm child, quiet, lent or rebuilding grant. The clock starts below `observedBasisPoints` and survives a tree that wanders up to `releaseBasisPoints` (hysteresis: a build whose loop breathes around the threshold stays idle instead of restarting its window for hours, the stall of the orphaned `run-many` of 2026-12-05); a grant whose tree reaches `releaseBasisPoints` again loses its clock at the next heartbeat and is charged as before, so a grant that is idle only between phases regrows within one heartbeat. A pure function that every language ports as written.
 * @see ../🧪️tests/💤️idle-grant/🔣️.json
 * @see ../🧪️tests/💤️idle-grant/🐍️oracle/🐍️.py */
export function idleHostMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"operation"|"retainReservation"|"reservedMegabytes"|"observedMegabytes"|"holder"|"label"|"quiet"|"lentSinceMs"|"phase"|"rebuildBookedAtMs"|"rebuildScopeMode"|"lowSinceMs"|"childlessSinceMs">,nowMs:number):number|undefined{
 const rules=policy.memory.idle,observed=grant.observedMegabytes;
 if(rules===undefined||grant.lowSinceMs===undefined||typeof observed!=="number"||grant.operation==="graph-plan"||grant.holder!==undefined||grant.label==="graph-farm"||grant.quiet===true||grant.lentSinceMs!==undefined||grant.phase==="rebuild"||grant.rebuildBookedAtMs!==undefined||grant.rebuildScopeMode==="fixed-retained")return undefined;
 if(observed*10000>=grant.reservedMegabytes*(rules.releaseBasisPoints??rules.observedBasisPoints))return undefined;
 const low=nowMs-grant.lowSinceMs,childless=grant.childlessSinceMs===undefined?-1:nowMs-grant.childlessSinceMs;
 if(low<rules.afterMilliseconds&&!(childless>=rules.childlessAfterMilliseconds&&low>=rules.childlessAfterMilliseconds))return undefined;
 if(observed<=0&&grant.retainReservation===true)return 0;
 return Math.min(grant.reservedMegabytes,Math.max(grant.operation==="interactive-service"||grant.operation==="unadmitted-run"?rules.serviceKeepMegabytes??rules.keepMegabytes:rules.keepMegabytes,Math.ceil(observed*rules.keepBasisPoints/10000)));
}

/** 🔦️ What `repo capacity status` and `repo doctor` say about a grant the broker charges as idle ({@link idleHostMegabytesV1}): `orphaned` when its process also had no live child for `memory.idle.childlessAfterMilliseconds` (no job, no compiler: the work it funded is gone), else `idle`; with how long it has held little and what it is charged instead. `undefined` for a grant that is charged as before.
 * @see ../🧪️tests/💤️idle-grant/🔣️.json */
export function idleHostGrantReportV1(policy:HostCapacityPolicyV1,grant:HostGrantV1,nowMs:number):Readonly<{kind:"idle"|"orphaned";idleMilliseconds:number;chargedMegabytes:number}>|undefined{
 const idle=idleHostMegabytesV1(policy,grant,nowMs),rules=policy.memory.idle;
 if(idle===undefined||rules===undefined||grant.lowSinceMs===undefined)return undefined;
 return Object.freeze({kind:grant.childlessSinceMs!==undefined&&nowMs-grant.childlessSinceMs>=rules.childlessAfterMilliseconds?"orphaned" as const:"idle" as const,idleMilliseconds:nowMs-grant.lowSinceMs,chargedMegabytes:committedHostMegabytesV1(policy,shedIdleUnitPeaksV1(policy,[grant],[],nowMs)[0]!,nowMs)});
}

/** ♻️ Whether the ledger may take a grant back and why: `dead` when its holder process is gone (the ledger reclaims the row itself), `idle` when it is the orphaned grant of {@link idleHostGrantReportV1} (no job and no compiler under it for `memory.idle.childlessAfterMilliseconds`) that holds at most `memory.idle.keepMegabytes` (0 MB, 0 CPU: the work it funded is gone); a resident service (`interactive-service`) never is, it holds little by design. The holder's own client asks the same question of its grant at every heartbeat and gives it back with the notice `grantReleased`, so the ledger never takes a grant from a live holder. `undefined` for every other grant. A pure function that every language ports as written.
 * @see ../🧪️tests/♻️reclaim/🔣️.json
 * @see ./🦀️.rs (`reclaim`) */
export function reclaimHostGrantV1(policy:HostCapacityPolicyV1,grant:HostGrantV1,nowMs:number,holderAlive:boolean=true):"dead"|"idle"|undefined{
 if(!holderAlive)return"dead";
 const rules=policy.memory.idle,report=idleHostGrantReportV1(policy,grant,nowMs);
 if(rules===undefined||report?.kind!=="orphaned"||grant.operation==="interactive-service"||typeof grant.observedMegabytes!=="number"||grant.observedMegabytes>rules.keepMegabytes)return undefined;
 return"idle";
}

/** 🪶️ What a ramping grant is still charged for memory it does not hold: its reservation, except that a farm child (a grant that names a holder or carries the label `graph-farm`, whose memory sits inside the tree of the read and so inside what the host already reports used) is charged `childStartMegabytes` per job from its first second, or what it measurably holds when that is more, never more than it reserved, so an idle or booting child holds only its resident memory; and that a grant which held its ramp slot `rampIdleAfterMilliseconds` while using less than `rampIdleObservedBasisPoints` of it is idle, not growing, and keeps only the larger of `rampIdleKeepMegabytes` and `rampIdleKeepBasisPoints` of what it really holds (never more than it reserved): a reservation is what a job needs, so the unused rest of a worst-case estimate is released to the others; without those two numbers the whole reservation stays charged. A grant that has run `settledAfterMilliseconds` since it was admitted or resumed and has been measured is settled: its estimate is a guess and its measurement is a fact, so it is charged `settledKeepBasisPoints` of what it holds (never under `rampIdleKeepMegabytes`, never more than it reserved), re-read at every heartbeat, so growth is followed within one beat and the unused rest of a worst-case estimate (a read of an eight-hour refresh booked 14.3 GB for 4.3 GB held) is spare for the farm and the pools at once. A grant whose measurements are known (a measured peak, `elastic.minimumObservations` heartbeats, `elastic.warmupMilliseconds` of age) is also reclaimed after its peak, whatever share of its reservation it holds and long before it settles: its charge converges within `elastic.convergeMilliseconds` to what it holds plus its growth margin ({@link hostElasticMarginMegabytesV1}), so a long-running run that booked four jobs and holds a quarter of that goes back to the queue while a job that still rises keeps twice its steepest rise. A pure function of its arguments.
 * @see ../🧪️tests/🟦️.ts
 * @see ../📏️decision/💳️charge/🧪️tests/curve-keep.py */
export function keptHostMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"operation"|"reservedMegabytes"|"observedMegabytes"|"admittedAtMs"|"resumedAtMs"|"jobs"|"holder"|"label"|"quiet"|"curveMegabytes"|"peakMegabytes"|"observations"|"riseMegabytes"|"lentSinceMs"|"phase"|"rebuildBookedAtMs"|"lowSinceMs"|"childlessSinceMs"|"unitPeakMegabytes"|"rebuildScopeMode"|"footprintUnknown">,nowMs:number):number{
 if(grant.footprintUnknown===true)return grant.reservedMegabytes;
 const idle=idleHostMegabytesV1(policy,grant,nowMs),before=keptBeforeIdleV1(policy,grant,nowMs);
 return Math.max(Math.min(idle===undefined?before:Math.min(idle,before),unobservedHostMegabytesV1(policy,grant,nowMs)??Infinity),unitPeakHostMegabytesV1(policy,grant));
}

/** 🪨️ The least a grant that carries a measured `unitPeakMegabytes` is ever charged: its peak plus `memory.unitPeak.marginBasisPoints`, never more than it reserved; 0 without the rule, without a peak, for a quiet grant. Every shrink (settled, elastic, idle, the resident-only charge after the ramp) stays above it, so a later unit spike (one rustc unit of 3647 MB) never meets a budget a shrink gave away. A pure function that every language ports as written.
 * @see ../🧪️tests/🪨️unit-peak/🟦️.ts
 * @see ./💳️charge/🦀️.rs (`unit_peak`) */
export function unitPeakHostMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"reservedMegabytes"|"quiet"|"unitPeakMegabytes">):number{
 const rules=policy.memory.unitPeak;
 return rules===undefined||grant.quiet===true||grant.unitPeakMegabytes===undefined?0:Math.min(grant.reservedMegabytes,Math.ceil(grant.unitPeakMegabytes*(10000+rules.marginBasisPoints)/10000));
}

/** 🎰️ How many grants that were sized below the default (`rampSlot`) may ramp at once: `memory.maximumRamping` or, when the host carries more default cargo reservations (`gates.cargo.megabytes`) above its floor, that many (a 32 GB host: 7, a 16 GB host: 3, a 64 GB host: 15; derived from the memory, never a host list), so the bound on what a wrong estimate may overshoot is the one the default reservation would have had, and a host with idle memory does not serialize every admission behind two ramps.
 * @see ../🧪️tests/🎢️ramp-slots/🟦️.ts
 * @see ./🎫️queue/🦀️.rs (`ramp_slots`) */
export function hostRampSlotsV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">):number{
 return Math.max(policy.memory.maximumRamping,Math.floor(Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host))/Math.max(1,policy.gates.cargo.megabytes)));
}

/** 🚪️ Whether a ramping grant stops holding its ramp slot: it held it `rampIdleAfterMilliseconds` without using `rampIdleObservedBasisPoints` of what it reserved (an inner gate or a lock, not growth), or it was never measured for `memory.unobserved.afterMilliseconds` (its tree sits inside another grant's: nothing of its own grows). Its unrealized reservation still counts as committed memory, to the bound of {@link unobservedHostMegabytesV1}. A pure function that every language ports as written.
 * @see ./💳️charge/🦀️.rs (`idle_at_gate`) */
export function hostIdleAtGateV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"operation"|"reservedMegabytes"|"observedMegabytes"|"admittedAtMs"|"resumedAtMs"|"holder"|"label"|"quiet"|"rebuildScopeMode">,nowMs:number):boolean{
 const rules=policy.memory;
 if(rules.rampIdleAfterMilliseconds===undefined||rules.rampIdleObservedBasisPoints===undefined||nowMs-(grant.resumedAtMs??grant.admittedAtMs)<rules.rampIdleAfterMilliseconds)return false;
 return typeof grant.observedMegabytes==="number"?grant.observedMegabytes*10000<grant.reservedMegabytes*rules.rampIdleObservedBasisPoints:unobservedHostMegabytesV1(policy,grant,nowMs)!==undefined;
}

/** 📉️ The least a settled or idle ramping grant is charged above what it holds: `memory.rampIdleKeepMegabytes`, except that a grant of a class with a measured curve (`curveMegabytes`) keeps only the growth margin of its curve above what it holds (the larger of `elastic.marginMinimumMegabytes` and `elastic.curveKeepBasisPoints` of what the curve still adds), never more than the constant: a cargo job that holds 512 MB of the 4027 MB its class peaks at is charged 1391 MB, not 3072 MB, so the headroom its long ramp over-reserved goes to the waiting requests. The charge never falls under what the grant holds (the ledger books the larger of both) and follows its growth at the next heartbeat. A pure function that every language ports as written.
 * @see ../🧪️tests/📉️kept-curve/🐍️.py */
export function hostKeepFloorMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"observedMegabytes"|"curveMegabytes">):number{
 const rules=policy.memory,constant=rules.rampIdleKeepMegabytes??0,elastic=rules.elastic;
 if(elastic===undefined||typeof grant.curveMegabytes!=="number")return constant;
 const held=grant.observedMegabytes??0;
 return Math.min(constant,held+Math.max(elastic.marginMinimumMegabytes,Math.ceil(Math.max(0,grant.curveMegabytes-held)*elastic.curveKeepBasisPoints/10000)));
}

const keptBeforeIdleV1=(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1&Pick<HostGrantV1,"jobs">,nowMs:number):number=>{
 return Math.min(keptByAgeV1(policy,grant,nowMs),elasticHostMegabytesV1(policy,grant,nowMs)??Infinity);
};

const keptByAgeV1=(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1&Pick<HostGrantV1,"jobs">,nowMs:number):number=>{
 const rules=policy.memory;
 if(rules.childStartMegabytes!==undefined&&(grant.holder!==undefined||grant.label==="graph-farm"))return Math.min(grant.reservedMegabytes,Math.max(grant.observedMegabytes??0,grant.jobs*rules.childStartMegabytes));
 const settled=rules.settledAfterMilliseconds!==undefined&&rules.settledKeepBasisPoints!==undefined&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)>=rules.settledAfterMilliseconds&&typeof grant.observedMegabytes==="number"&&grant.observedMegabytes>0;
 if(settled)return Math.min(grant.reservedMegabytes,Math.max(hostKeepFloorMegabytesV1(policy,grant),Math.ceil(grant.observedMegabytes!*rules.settledKeepBasisPoints!/10000)));
 const idle=rules.rampIdleAfterMilliseconds!==undefined&&rules.rampIdleObservedBasisPoints!==undefined&&rules.rampIdleKeepMegabytes!==undefined&&rules.rampIdleKeepBasisPoints!==undefined&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)>=rules.rampIdleAfterMilliseconds&&typeof grant.observedMegabytes==="number"&&grant.observedMegabytes*10000<grant.reservedMegabytes*rules.rampIdleObservedBasisPoints;
 if(idle)return Math.min(grant.reservedMegabytes,Math.max(hostKeepFloorMegabytesV1(policy,grant),Math.ceil(grant.observedMegabytes!*rules.rampIdleKeepBasisPoints!/10000)));
 return rules.elastic!==undefined&&rules.rampIdleAfterMilliseconds!==undefined&&typeof grant.curveMegabytes==="number"&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)>=rules.rampIdleAfterMilliseconds?Math.min(grant.reservedMegabytes,Math.max(grant.curveMegabytes,grant.observedMegabytes??0)):grant.reservedMegabytes;
};

/** 🫧️ What a grant that retains its reservation is charged once it has settled: a long-running grant (`cargo-orchestration` holds 1536 MB for an hour while its cargo uses 550 MB) is charged what it measurably holds plus a margin, the larger of `memory.retainedKeepBasisPoints` of it and `memory.retainedKeepMegabytes` more, never more than it reserved, so its idle headroom stops counting as unrealized memory against everyone else and a waiting request fits the memory that is really free; unchanged while it is young (`memory.settledAfterMilliseconds` since admission or resume), unobserved, a graph plan (the reservation of its worker is the no-kill guarantee) or a holder of farm children. A grant that grows back into its reservation is seen at its next measurement and the warden protects the host meanwhile.
 * @see decideHostCapacityV1
 * @see ../🧪️tests/🚏️idle-reservation/🟦️.ts */
export function settledRetainedHostMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"operation"|"reservedMegabytes"|"observedMegabytes"|"admittedAtMs"|"resumedAtMs"|"holder">,nowMs:number):number{
 const rules=policy.memory,observed=grant.observedMegabytes;
 if(rules.settledAfterMilliseconds===undefined||rules.retainedKeepMegabytes===undefined||rules.retainedKeepBasisPoints===undefined||grant.operation==="graph-plan"||grant.holder!==undefined||typeof observed!=="number"||observed<=0||nowMs-(grant.resumedAtMs??grant.admittedAtMs)<rules.settledAfterMilliseconds)return grant.reservedMegabytes;
 return Math.min(grant.reservedMegabytes,Math.max(Math.ceil(observed*rules.retainedKeepBasisPoints/10000),observed+rules.retainedKeepMegabytes));
}

/** 🎚️ What the elastic charge of a grant reads: the row with the measurements merged from its sidecar and the measured curve of its class. */
export type HostElasticGrantV1=Pick<HostGrantV1,"operation"|"reservedMegabytes"|"observedMegabytes"|"peakMegabytes"|"observations"|"riseMegabytes"|"curveMegabytes"|"admittedAtMs"|"resumedAtMs"|"holder"|"label"|"quiet">;

const elasticOf=(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1):HostElasticPolicyV1|undefined=>{
 const rules=policy.memory.elastic;
 return rules===undefined||grant.quiet===true||grant.holder!==undefined||grant.label==="graph-farm"||typeof grant.peakMegabytes!=="number"||(grant.observations??0)<rules.minimumObservations?undefined:rules;
};

/** 📈️ The growth margin a settled grant keeps above what it holds, read off the measured curve of its operation: the largest of the floor `marginMinimumMegabytes`, `riseFactor` times the steepest rise between two heartbeats its own tree made within `riseWindowMilliseconds` (`riseMegabytes`, its steepness now) and `curveKeepBasisPoints` of what the measured peak of its class (`curveMegabytes`: the learned peaks, for a build the rustc units of the crates it builds) still adds above what it holds. A grant past a peak it reached long ago keeps nothing for it: the margin follows the curve, not the history. `undefined` where the grant is not elastic (see {@link elasticHostMegabytesV1}) or is a graph plan, whose margin is the slack of its class estimate.
 * @see ../🧪️tests/📉️elastic-curve/🐍️oracle/🐍️.py */
export function hostElasticMarginMegabytesV1(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1):number|undefined{
 const rules=elasticOf(policy,grant);
 if(rules===undefined||grant.operation==="graph-plan")return undefined;
 return Math.max(rules.marginMinimumMegabytes,rules.riseFactor*(grant.riseMegabytes??0),Math.ceil(Math.max(0,(grant.curveMegabytes??0)-(grant.observedMegabytes??0))*rules.curveKeepBasisPoints/10000));
}

/** 🎚️ The elastic charge of a grant that retains its reservation: its whole reservation during the initial ramp window (`warmupMilliseconds` since admission or resume and `minimumObservations` heartbeats), then converging linearly within `convergeMilliseconds` to what it holds now plus its growth margin ({@link hostElasticMarginMegabytesV1}). Never under what the grant holds now, never over its reservation; `undefined` while it ramps, for a quiet grant, a holder or a farm child, an unobserved grant and a policy without elastic reservations. A graph plan is elastic too, by its own rule: its reservation is a ceiling, its charge follows what it holds (never under `planPeakKeepBasisPoints` of its peak, plus the `classKeepBasisPoints` slack of its class estimate, and without a rise term: the rise of a plan is its ramp from nothing to the peak, which once kept a 4.9 GB plan charged its whole 7.5 GB). A pure function that every language ports as written.
 * @see ../🧪️tests/🎚️elastic-reservation/🐍️.py
 * @see ../🧪️tests/📉️elastic-curve/🐍️oracle/🐍️.py */
export function elasticHostMegabytesV1(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1,nowMs:number):number|undefined{
 const rules=elasticOf(policy,grant);
 if(rules===undefined)return undefined;
 const age=nowMs-(grant.resumedAtMs??grant.admittedAtMs);
 if(age<rules.warmupMilliseconds)return undefined;
 const held=grant.observedMegabytes??0,reserved=grant.reservedMegabytes,plan=grant.operation==="graph-plan";
 const kept=plan?Math.max(held,Math.ceil(grant.peakMegabytes!*rules.planPeakKeepBasisPoints/10000)):held,margin=plan?Math.max(rules.marginMinimumMegabytes,Math.ceil(Math.max(0,reserved-kept)*rules.classKeepBasisPoints/10000)):hostElasticMarginMegabytesV1(policy,grant)!,target=Math.min(reserved,kept+margin);
 return reserved-Math.floor((reserved-target)*Math.min(age-rules.warmupMilliseconds,rules.convergeMilliseconds)/rules.convergeMilliseconds);
}

/** 🫥️ What the ledger charges a grant whose tree was never measured once it is older than `memory.unobserved.afterMilliseconds`: the larger of `keepMegabytes` and `keepBasisPoints` of its reservation, never more than it reserved. A reservation is "not yet resident" for a bounded window only; a young, measured, graph-plan, farm, quiet or fixed-scope grant is `undefined` (charged by its other rules).
 * @see ../🧪️tests/🫥️unobserved/🟦️.ts */
export function unobservedHostMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"operation"|"reservedMegabytes"|"observedMegabytes"|"admittedAtMs"|"resumedAtMs"|"holder"|"label"|"quiet"|"rebuildScopeMode"|"footprintUnknown">,nowMs:number):number|undefined{
 const rules=policy.memory.unobserved;
 if(rules===undefined||grant.footprintUnknown===true||typeof grant.observedMegabytes==="number"||grant.operation==="graph-plan"||grant.holder!==undefined||grant.label==="graph-farm"||grant.quiet===true||grant.rebuildScopeMode==="fixed-retained"||nowMs-(grant.resumedAtMs??grant.admittedAtMs)<rules.afterMilliseconds)return undefined;
 return Math.min(grant.reservedMegabytes,Math.max(rules.keepMegabytes,Math.ceil(grant.reservedMegabytes*rules.keepBasisPoints/10000)));
}

/** 🏋️ Whether a waiting request is heavy (`wait.heavyBasisPoints`): its whole need (fixed plus preferred jobs times the memory per job, never above `cap`) is above that share of the memory the host may book (`cap` less the budget share), so two of them never fit together. A growth, an in-place upgrade, a rebuild, an elastic, quiet or lent request and a graph plan (it starts shrunk by design) are never heavy; a policy without the field has none; and a request whose whole need is above `reachableMegabytes` (what the host could give if everything of ours ended: the other programs hold the rest) is not heavy either, because waiting for the whole would be waiting for ever (the incident of 2026-12-18: a top cargo request of 16014 MB whole and 2064 MB least waited 30 minutes beside 6786 MB of spare memory while the line printed its least need). A pure function that every language ports as written.
 * @see ../🧗️ladder/🟦️.ts
 * @see ../🧪️tests/🧗️ladder/🐍️.py */
export function hostHeavyWaiterV1(policy:HostCapacityPolicyV1,cap:number,waiter:Pick<HostWaiterV1,"request"|"grow"|"upgrade"|"rebuild">,reachableMegabytes:number=Infinity):boolean{
 const share=policy.wait.heavyBasisPoints,request=waiter.request;
 if(share===undefined||request.priority==="lent"||request.quiet===true||request.elastic===true||request.operation==="graph-plan"||waiter.grow===true||waiter.upgrade===true||waiter.rebuild!==undefined||hostGrowthParentV1(request.label)!==undefined)return false;
 const whole=Math.min(request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes,cap);
 return whole<=reachableMegabytes&&whole*10000>Math.floor(cap*policy.memory.budgetBasisPoints/10000)*share;
}

/** 🍽️ What the ledger charges a resident service once its build is over: a grant of the operation `interactive-service` that declared `servingSinceMs` is charged, from `memory.serving.afterMilliseconds` later, the larger of `keepMegabytes` and `keepBasisPoints` of what its tree measurably holds, never more than it reserved; `undefined` while it builds (no declaration, not yet due, unmeasured), while a rebuild books its memory again (`rebuildBookedAtMs`) and without the policy rule. A pure function that every language ports as written.
 * @see ../🧗️ladder/🟦️.ts
 * @see ../🧪️tests/🧗️ladder/🐍️.py */
export function servingHostMegabytesV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"operation"|"reservedMegabytes"|"observedMegabytes"|"servingSinceMs"|"rebuildBookedAtMs">,nowMs:number):number|undefined{
 const rules=policy.memory.serving,observed=grant.observedMegabytes;
 if(rules===undefined||grant.operation!=="interactive-service"||grant.servingSinceMs===undefined||grant.rebuildBookedAtMs!==undefined||typeof observed!=="number"||nowMs-grant.servingSinceMs<rules.afterMilliseconds)return undefined;
 return Math.min(grant.reservedMegabytes,Math.max(rules.keepMegabytes,Math.ceil(observed*rules.keepBasisPoints/10000)));
}

/** 🧾️ The memory the ledger charges a grant that retains its reservation, the one figure every reader of the ledger uses: the smaller of its settled charge ({@link settledRetainedHostMegabytesV1}) and its elastic charge ({@link elasticHostMegabytesV1}), its whole reservation while neither applies or a funded custody boundary is active. The decision books it, hold-and-wait releases it when the grant is preempted, and the warden (`readHostWardenGrantsV1`) tolerates exactly it, so no reader holds a grant to more or less than another. */
export function chargedHostMegabytesV1(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1&Pick<HostGrantV1,"label"|"quiet"|"operation"|"reservedMegabytes"|"observedMegabytes"|"admittedAtMs"|"resumedAtMs"|"holder"|"lentSinceMs"|"phase"|"rebuildBookedAtMs"|"rebuildScopeMode"|"lowSinceMs"|"childlessSinceMs"|"retainReservation"|"unitPeakMegabytes"|"servingSinceMs"|"footprintUnknown">,nowMs:number):number{
 if(grant.footprintUnknown===true||grant.rebuildBookedAtMs!==undefined||grant.rebuildScopeMode==="fixed-retained")return grant.reservedMegabytes;
 const unobserved=unobservedHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes;
 const floor=unitPeakHostMegabytesV1(policy,grant);
 if(grant.operation==="interactive-service"&&grant.retainReservation===true)return Math.max(Math.min(idleHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes,unobserved,servingHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes),floor);
 return Math.max(Math.min(settledRetainedHostMegabytesV1(policy,grant,nowMs),elasticHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes,idleHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes,unobserved),floor);
}

/** 🌱️ Whether a decayed grant needs its reservation back: its heartbeat just saw the resident set rise (`observedMegabytes` now, against what the grant held at its previous heartbeat) by at least `regrowBasisPoints` of its growth margin while its charge sits under the reservation. The answer is the megabytes it asks to be charged again, its reservation; the holder asks for them as an in-place growth (an upgrade request of its own id), which waits in the fair queue behind the memory of the others and may preempt a newer lower-priority grant through the hold-and-wait rules. `undefined` when nothing is asked. A pure function of its arguments.
 * @see ../🧪️tests/📉️elastic-curve/🐍️oracle/🐍️.py */
export function hostRegrowMegabytesV1(policy:HostCapacityPolicyV1,grant:HostElasticGrantV1,observedMegabytes:number,nowMs:number):number|undefined{
 const rules=elasticOf(policy,grant),margin=hostElasticMarginMegabytesV1(policy,grant),charge=elasticHostMegabytesV1(policy,grant,nowMs);
 if(rules===undefined||margin===undefined||charge===undefined||charge>=grant.reservedMegabytes)return undefined;
 return (observedMegabytes-(grant.observedMegabytes??0))*10000>=margin*rules.regrowBasisPoints?grant.reservedMegabytes:undefined;
}

/** 🪨️ Releases the unit-peak floor ({@link unitPeakHostMegabytesV1}) of every idle grant ({@link idleHostMegabytesV1}) that no waiting growth belongs to: a grant whose tree held under `memory.idle.observedBasisPoints` of its reservation for `memory.idle.afterMilliseconds` runs no unit and cannot start one without asking for the memory first (the compiler wrapper asks a growth request, which is admitted against the host), so its unit peak is not a memory it can use; booking it pays for nothing and starves the queue (a 7106 MB peak above a 2989 MB reservation charged the full 2989 MB for a grant that held 321 MB, while a grant without a measured peak was charged what it held). The idle charge then applies as it does to a grant without a peak. A grant that a growth waits for keeps its floor, because that floor is the share of its own growth ({@link hostGrowthOfV1}) and a released share would go to the requests ahead of the growth. A pure view like {@link lendIdleReservationsV1}; returns the ledger itself when nothing is released.
 * @see ../🧪️tests/🪨️idle-unit-peak/🟦️.ts
 * @see ./💳️charge/🦀️.rs (`shed_unit_peaks`) */
export function shedIdleUnitPeaksV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly HostGrantV1[]{
 if(policy.memory.unitPeak===undefined||policy.memory.idle===undefined)return ledger;
 const growing=new Set(waiters.map(waiter=>hostGrowthOfV1(ledger,waiter)));
 let shed=false;
 const view=ledger.map(grant=>{
  if(grant.unitPeakMegabytes===undefined||growing.has(grant.id)||idleHostMegabytesV1(policy,grant,nowMs)===undefined)return grant;
  shed=true;const {unitPeakMegabytes:_peak,...rest}=grant;return Object.freeze(rest) as HostGrantV1;
 });
 return shed?Object.freeze(view):ledger;
}

/** 🛠️ Whether a grant works at all, the only grants that keep the idle override of the front waiter away: everything but a resident `interactive-service`, which holds memory (the ledger charges it by what it observes) for as long as it is served and so would starve a request that waited out `load.overrideAfterMilliseconds` for ever. A `quiet` grant still counts as working: it ends on its own, so an upgrade or a request waits for it. A pure function that every language ports as written.
 * @see ./🧪️tests/🟦️.ts */
export const hostWorkingGrantV1=(grant:Pick<HostGrantV1,"operation">):boolean=>grant.operation!=="interactive-service";

/** 🧮️ Decides, for a host sample, the live grants and the queue, which requests start now and with how many jobs; a pure function of its arguments. Reservations count in full (or by what the grant already holds when that is more) only while a grant ramps up, i.e. for the time its class needs to reach its peak (`rampMilliseconds` of the grant, else `memory.rampMilliseconds`; restarted by `resumedAtMs`), then the memory it really holds speaks for itself; at most `memory.maximumRamping` grants whose reservation was shrunk below the default (`rampSlot`) may ramp at once, so a wrong estimate can overshoot with a bounded number of runs only. A lent grant (its process only waits in a queue) counts neither memory nor cores nor fair-share weight and does not count as running for the override. A waiter refused for memory or load does not hold later ones back: they pass while they fit. It becomes a strict barrier only if finishing our own grants would admit it (foreign pressure never creates a barrier, draining cannot help it) and it has waited `wait.bypassMilliseconds` or been overtaken `wait.maximumBypasses` times, counting grants admitted since it arrived; so it cannot starve. A batch waiter older than `wait.agingMilliseconds` ranks as interactive, so a stream of interactive requests cannot starve it. Interactive before batch holds only while the head is young: once a head aged (a batch request that waited `wait.agingMilliseconds`), a later interactive request no longer passes its barrier or its line (`wait.interactiveAhead` ends for it) and is admitted ahead of it only when it fits beside what the head needs once everything running has ended (EASY backfill: the reservation of the head is never delayed by a later request) (the backfill window before it, `hostBackfillBoundMillisecondsV1`, is unchanged and covered by the backfill suite). The wait of a head is therefore bounded by the aging time plus the end of the grants that ran when it aged, whatever stream follows it. The strict reservation lasts until the head waited `wait.starvedMilliseconds` (`hostReservationEndMillisecondsV1`); from then on a request that fits runs ahead of it only while it fits beside what the head needs once every grant that ran when the head arrived has ended (the grants admitted since stay counted), so the head still starts no later than the end of those grants and a head that only a long-running grant can free does not idle the host. The load only scales jobs down: foreign load (editors, indexers) never refuses a request whose memory fits, it is admitted with its minimum jobs; the cores of our own grants plus the request are what must stay under `load.perCoreCeiling` per core. An upgrade request (`upgrade`) replaces the live grant of its id: it is decided as the same request in the world where that grant is released and the memory it observably holds is returned, so only the difference has to fit (an upgrade that grows nothing always fits), and its cores, ramp slot and the override count without the old grant; except that an upgrade is never refused for memory while every other live grant is a quiet grant that itself waits to grow (it executes nothing and releases nothing before it grows, so waiting for it is a circular wait that also blocks the queue behind the barrier): nothing of ours competes, so the first such upgrade in queue order is admitted at the largest size that fits now (never under what the grant holds, reason `override`) with as many jobs as that memory carries at the learned footprint of one job (`fixedMegabytes` + jobs x `perJobMegabytes`, never fewer than one), and the run goes on, instead of waiting for memory that foreign processes or the other waiting runs hold. A quiet request passes the strict barrier while fewer than `memory.maximumQuiet` quiet grants are live, never becomes a barrier head and does not count as overtaking the heads, because it is small, bounded and every hard stop still applies to it. A grow request (`grow`, which only the holder of a grant that runs with fewer jobs than it asked for evaluates, never written to the queue) is decided after every waiting request and takes nothing from them: it waits `queue-order` while any other request waits or the queue is held behind a barrier, `ramp` while the reservation of its previous growth still ramps up (not yet observed, so it cannot grow twice on the same memory; the admission reservation counts in full while it ramps, so a run may grow right after it was admitted), a soft stop like any request, and otherwise grows to the most jobs whose memory fits with the memory of `growSpareJobs` more jobs left free (the protocol's hysteresis margin) and whose cores fit the load room; it never shrinks a reservation, never becomes a barrier and never takes the partial path of an upgrade. An elastic request (`elastic`, the workers a running build asks for beside its own grant and does without) is decided after every other request like a grow request: it waits `queue-order` while any other request waits or a barrier holds, takes only what fits now and never becomes a barrier head or an override. Our own booked cores never keep an agent session from its first job: a request whose session holds no other live grant (and was given none earlier in the same evaluation) is admitted with its minimum jobs whenever its memory fits and no soft stop applies, even when the cores of our grants already reach `load.perCoreCeiling` per core (while they stay below that ceiling plus one core per core of the host), so every agent progresses and the ceiling bounds everything beyond one job per session. An upgrade whose whole request fits the memory but not the cores our other grants book is admitted (`reduced`) with the most jobs those cores leave once the minimum jobs of every fresh or quiet request served after it are set aside (so a growth never takes the cores a later small request needs, with or without an agent session), or with one job under the session rule, and keeps the memory of its whole request (a run's memory does not shrink with its jobs; the grower adds jobs when cores free up), instead of waiting for another run to end. */
export function evaluateHostCapacityV1(policy:HostCapacityPolicyV1,host:HostSampleV1,ledgered:readonly HostGrantV1[],asked:readonly HostWaiterV1[],nowMs:number):HostEvaluationV1{
 const granted=shedIdleUnitPeaksV1(policy,ledgered,asked,nowMs),waiters=hostInstallTopV1(asked),lane=hostLightLaneV1(policy,host,granted.filter(row=>row.nestedIn===undefined),waiters,nowMs);
 if(lane===undefined)return evaluateWithoutLaneV1(policy,host,granted,waiters,nowMs);
 const parked=hostLoanParkedV1(policy,granted.filter(row=>row.nestedIn===undefined),lane.waiters,nowMs),started=lane.decisions.map(row=>({id:row.id,operation:"command",jobs:row.jobs,cpu:1,reservedMegabytes:row.reservedMegabytes,admittedAtMs:nowMs,observedMegabytes:row.reservedMegabytes,pid:0,startMs:0,bootAtMs:0}) as unknown as HostGrantV1),rest=evaluateWithoutLaneV1(policy,lane.host,[...granted,...started],lane.waiters.filter(waiter=>!parked.has(waiter.request.id)),nowMs);
 const withheld=host.availableMegabytes-lane.host.availableMegabytes;
 return topUpHostLaneV1(host,waiters,lendHostLaneToLentV1(policy,host,granted,waiters,lane,lendHostLaneV1(policy,host,granted,waiters,lane,Object.freeze({...rest,...withheld>0?{laneMegabytes:withheld}:{},decisions:Object.freeze([...lane.decisions,...rest.decisions,...lane.waiters.filter(waiter=>parked.has(waiter.request.id)).map(waiter=>Object.freeze({id:waiter.request.id,verdict:"wait" as const,jobs:0,reservedMegabytes:0,reason:"queue-order" as const}))])}),nowMs),nowMs));
}

/** 🎟️ Whether a grant borrowed the idle light lane: its admission names the loan as its `reason`; the rule beside it is the one the loop admitted the head by. A pure function that every language ports as written.
 * @see ../🧪️tests/🎟️lane-loan/🟦️.ts */
export const hostLaneBorrowerV1=(grant:Pick<HostGrantV1,"admission"|"operation">):boolean=>grant.operation!=="interactive-service"&&grant.admission?.reason==="lane-loan";

/** 📐️ Tops up an elastic request (`minimumMegabytes` below its whole ask) that the light lane admitted at its minimum to the largest amount that fits, `max(minimum, min(ask, spare))`, where `spare` is the memory the host has beyond its floor, the pressure charge, what the grants hold unrealized and what the admissions of the round booked before it: a root booking 3978 MB with a least of 768 MB is not held at 768 MB beside 2533 MB of spare memory (the warden would end it above its grant). Requests are topped up in the order of the lane, each from what the earlier ones left. A pure function that every language ports as written.
 * @see ../🧪️tests/📐️elastic-largest-fit/🟦️.ts */
export function topUpHostLaneV1(host:HostSampleV1,waiters:readonly HostWaiterV1[],evaluation:HostEvaluationV1):HostEvaluationV1{
 const lane=evaluation.decisions.filter(row=>row.verdict==="admit"&&row.reason==="light-lane"),elastic=(row:HostDecisionV1)=>{const request=waiters.find(waiter=>waiter.request.id===row.id)?.request;return request!==undefined&&request.minimumMegabytes!==undefined&&request.minimumMegabytes<request.fixedMegabytes+row.jobs*request.perJobMegabytes?request:undefined;};
 if(!lane.some(elastic))return evaluation;
 let spare=Math.max(0,host.availableMegabytes-evaluation.floorMegabytes-(evaluation.chargedMegabytes??0)-evaluation.unrealizedMegabytes-evaluation.decisions.filter(row=>row.verdict==="admit"&&row.reason!=="light-lane").reduce((sum,row)=>sum+row.reservedMegabytes,0));
 const grown=new Map<string,number>();
 for(const row of lane){
  const request=elastic(row),granted=request===undefined?row.reservedMegabytes:Math.max(request.minimumMegabytes!,Math.min(request.fixedMegabytes+row.jobs*request.perJobMegabytes,spare));
  if(granted!==row.reservedMegabytes)grown.set(row.id,granted);
  spare=Math.max(0,spare-granted);
 }
 return grown.size===0?evaluation:Object.freeze({...evaluation,decisions:Object.freeze(evaluation.decisions.map(row=>grown.has(row.id)?Object.freeze({...row,reservedMegabytes:grown.get(row.id)!}):row))});
}

/** 🔓️ The small requests a running lane borrower parks behind its loan (`queue-order`): those of other processes that waited less than `wait.agingMilliseconds`, so a resident borrower that never ends cannot hold every later request for ever; the follow-up of the borrower's own process is never parked (the lane serves it) and a request that waited the bound is decided by memory alone. A pure function that every language ports as written.
 * @see ../🧪️tests/🔓️loan-hold/🟦️.ts */
export function hostLoanParkedV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):ReadonlySet<string>{
 const spec=(policy as HostCapacityPolicyV1&{lightLane?:HostLightLaneV1}).lightLane,borrowers=ledger.filter(hostLaneBorrowerV1),aging=policy.wait.agingMilliseconds;
 if(spec===undefined||borrowers.length===0)return new Set();
 return new Set(waiters.filter(waiter=>hostLightSmallV1(spec,ledger,waiter)&&!borrowers.some(grant=>grant.pid===waiter.pid)&&(aging===undefined||nowMs-(waiter.request.queuedSinceMs??waiter.arrivedAtMs)<aging)).map(waiter=>waiter.request.id));
}

/** 🎟️ The loan of an idle light lane: while no small request waits and no small grant runs in the lane, the head of the line whose least need fits only with the lane borrows it (reason `lane-loan`, its trace keeps the rule the loop admitted it by), once it waited `wait.headOfLineMilliseconds` or at once when nothing of ours runs, so a feasible heavy request never starves behind memory that nobody uses. One borrower at a time: its grant carries the reason `lane-loan`, so `hostLightLaneV1` books the whole lane as taken and a small request waits (reason `queue-order`) until the borrower ends. A growth of the only running grant counts as running alone: its own parent neither holds the lane nor makes the host busy. The pressure charge stays. The other requests keep the decision they had without the lane. Pure; mirrors `lend_lane` of the Rust decision library.
 * @see ../🧪️tests/🎟️lane-loan/🟦️.ts
 * @see ./🛤️light-lane/🦀️.rs (`lend_lane`) */
function lendHostLaneV1(policy:HostCapacityPolicyV1,host:HostSampleV1,granted:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],lane:NonNullable<ReturnType<typeof hostLightLaneV1>>,evaluation:HostEvaluationV1,nowMs:number):HostEvaluationV1{
 const spec=(policy as HostCapacityPolicyV1&{lightLane:HostLightLaneV1}).lightLane,ledger=granted.filter(row=>row.nestedIn===undefined),small=new Set(waiters.filter(waiter=>hostLightSmallV1(spec,ledger,waiter)).map(waiter=>waiter.request.id));
 if(ledger.some(hostLaneBorrowerV1))return evaluation;
 const growing=new Set(waiters.map(waiter=>hostGrowthOfV1(ledger,waiter))),others=ledger.filter(grant=>!growing.has(grant.id));
 if(small.size>0||lane.host.availableMegabytes>=host.availableMegabytes||others.some(grant=>hostLaneGrantV1(spec,grant)&&!hostResidentGrantV1(policy,grant,nowMs)))return evaluation;
 const queued=(id:string)=>waiters.find(waiter=>waiter.request.id===id)!,head=evaluation.decisions.find(row=>row.verdict==="wait"&&row.reason==="memory"&&queued(row.id).request.priority!=="lent");
 if(head===undefined)return evaluation;
 const waiter=queued(head.id),alone=!others.some(grant=>grant.lentSinceMs===undefined),patient=policy.wait.headOfLineMilliseconds!==undefined&&nowMs-(waiter.request.queuedSinceMs??waiter.arrivedAtMs)>=policy.wait.headOfLineMilliseconds;
 if(!alone&&!patient)return evaluation;
 const full=evaluateWithoutLaneV1(policy,host,granted,waiters,nowMs),borrowed=full.decisions.find(row=>row.id===head.id);
 if(borrowed===undefined||borrowed.verdict!=="admit")return evaluation;
 const before=new Map(evaluation.decisions.map(row=>[row.id,row] as const));
 return Object.freeze({...full,decisions:Object.freeze(full.decisions.map(row=>row.id===head.id?Object.freeze({...row,reason:"lane-loan" as const,trace:Object.freeze({spareMegabytes:row.trace?.spareMegabytes??0,ahead:row.trace?.ahead??0,rule:row.trace?.rule??"room" as const})}):before.get(row.id)?.verdict==="admit"?before.get(row.id)!:row.verdict==="admit"?Object.freeze({id:row.id,verdict:"wait" as const,jobs:0,reservedMegabytes:0,reason:"queue-order" as const}):row))});
}

/** 🤲 The idle light lane given to the lent class: a request of another machine (`lent`, served after every request of this one) is decided, and the spare memory is reported, against the host with the lane given back whenever the lane is idle (no small request waits, no small grant younger than `wait.agingMilliseconds` runs in it, no borrower holds it: a resident command or service that has held its small grant for hours is not a small request the lane waits for, and its reservation stays charged by the ledger), so a 16 GB worker lends the free memory it really has instead of withholding 1024 MB nobody asked for. Unlike the loan of the head of the line it parks nobody: the grant carries no `lane-loan` marker, so a small request that arrives afterwards is admitted by the lane at once (the lent action is never preempted, it only used what was idle; the small request may dip into the floor by at most the lane, and the pressure gate then refuses every further lent admission). Only the lent requests change their decision; the local requests keep theirs, and a lent request still waits behind every local request that holds back `lent`. Pure; mirrors `lend_lane_to_lent` of the Rust decision library.
 * @see ../🧪️tests/🎟️lane-loan/🟦️.ts
 * @see ../🧪️tests/🏚️resident-lane/🟦️.ts
 * @see ./🛤️light-lane/🦀️.rs (`lend_lane_to_lent`) */
function lendHostLaneToLentV1(policy:HostCapacityPolicyV1,host:HostSampleV1,granted:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],lane:NonNullable<ReturnType<typeof hostLightLaneV1>>,evaluation:HostEvaluationV1,nowMs:number):HostEvaluationV1{
 const spec=(policy as HostCapacityPolicyV1&{lightLane:HostLightLaneV1}).lightLane,ledger=granted.filter(row=>row.nestedIn===undefined),lent=new Set(waiters.filter(waiter=>waiter.request.priority==="lent"&&waiter.upgrade!==true&&waiter.grow!==true).map(waiter=>waiter.request.id));
 if(lent.size===0||lane.host.availableMegabytes>=host.availableMegabytes||evaluation.decisions.some(row=>row.reason==="lane-loan")||ledger.some(hostLaneBorrowerV1))return evaluation;
 if(waiters.some(waiter=>hostLightSmallV1(spec,ledger,waiter))||ledger.some(grant=>hostLaneGrantV1(spec,grant)&&nowMs-grant.admittedAtMs<policy.wait.agingMilliseconds))return evaluation;
 const full=evaluateWithoutLaneV1(policy,host,granted,waiters,nowMs),before=new Map(evaluation.decisions.map(row=>[row.id,row] as const));
 return Object.freeze({...full,decisions:Object.freeze(full.decisions.map(row=>lent.has(row.id)?row:before.get(row.id)??row))});
}

/** 🛠️ The install class: the waiters of the single-flight rebuild of the repo binary (`request.install`) get the priority `top` (head of the line, never overtaken), and the decision lets them count the reserved-but-unobserved memory of the ledger as reclaimable (`freeObserved`, `freeBudget` of the queue loop). Pure; mirrors `install_top` of the Rust decision library.
 * @see ../🧪️tests/🛠️install-priority/🟦️.ts */
export function hostInstallTopV1(waiters:readonly HostWaiterV1[]):readonly HostWaiterV1[]{
 return waiters.some(waiter=>waiter.request.install===true&&waiter.request.priority!=="lent")?waiters.map(waiter=>waiter.request.install===true&&waiter.request.priority!=="lent"?Object.freeze({...waiter,request:Object.freeze({...waiter.request,priority:"top" as const})}):waiter):waiters;
}

/** 🛤️ The declared light lane of the host policy (`lightLane`): the megabytes kept for small requests and the largest request that counts as small; `undefined` for a policy without one. */
export type HostLightLaneV1=Readonly<{megabytes:number;scaleBasisPoints?:number;maximumRequestMegabytes:number}>;

/** 🪟 The megabytes the lane keeps on this host: `megabytes`, or less on a smaller host when `scaleBasisPoints` is declared (the smaller of `megabytes` and that share of the total memory). A pure function that every language ports as written.
 * @see ../🧪️tests/🪟️lane-scale/🟦️.ts */
export const hostLightLaneMegabytesV1=(lane:HostLightLaneV1,host:Pick<HostSampleV1,"totalMegabytes">):number=>lane.scaleBasisPoints===undefined?lane.megabytes:Math.min(lane.megabytes,Math.floor(host.totalMegabytes*lane.scaleBasisPoints/10000));

/** 🛤️ The least memory a request needs to start: its minimum, never more than its fixed memory plus its least jobs.
 * @see hostLightLaneV1 */
const hostLeastNeedV1=(request:HostRequestV1):number=>Math.min(request.minimumMegabytes??Infinity,request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes);

/** 🛤️ Whether a running grant uses the light lane: a small grant of this machine's own work (at most `maximumRequestMegabytes`, neither lent out, quiet nor of the class `lent`): work of another machine that this one runs (`lent`) never occupies the lane, whatever its size, so it neither fills the lane nor keeps it from being given back to the lent class. A pure function that every language ports as written.
 * @see hostLightLaneV1 */
export const hostLaneGrantV1=(lane:HostLightLaneV1,grant:Pick<HostGrantV1,"lentSinceMs"|"quiet"|"priority"|"reservedMegabytes">):boolean=>grant.lentSinceMs===undefined&&grant.quiet!==true&&grant.priority!=="lent"&&grant.reservedMegabytes<=lane.maximumRequestMegabytes;

/** 🏠️ Whether a small grant is resident: held for `wait.agingMilliseconds` or longer, whatever its operation. A resident does not occupy the light lane, or three services of 340 MB would close it on a 16 GB host for as long as they live and no small request would start again; what it reserves counts against the ceiling like every other grant. A service is judged by its age like the rest, so a flood of new ones fills the lane and stops. A pure function that every language ports as written.
 * @see hostLightLaneV1
 * @see ../🧪️tests/🏠️resident-services/🟦️.ts */
export const hostResidentGrantV1=(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"admittedAtMs">,nowMs:number):boolean=>policy.wait.agingMilliseconds!==undefined&&nowMs-grant.admittedAtMs>=policy.wait.agingMilliseconds;

/** 🛤️ Whether a waiter is a small request of the light lane: no growth, upgrade, rebuild, elastic, quiet, prerequisite, lent or exclusive request, and a least need of at most `maximumRequestMegabytes`. A request of a scheduled job is as small as any other: `inherit` names the job whose tree asked, never a grant it holds.
 * @see hostLightLaneV1 */
export function hostLightSmallV1(lane:HostLightLaneV1,ledger:readonly HostGrantV1[],waiter:HostWaiterV1):boolean{
 const request=waiter.request;
 return waiter.upgrade!==true&&waiter.grow!==true&&waiter.rebuild===undefined&&request.elastic!==true&&request.quiet!==true&&request.prerequisite!==true&&request.priority!=="lent"&&request.exclusiveKey===undefined&&hostGrowthOfV1(ledger,waiter)===undefined&&hostLeastNeedV1(request)<=lane.maximumRequestMegabytes;
}

/** 🛤️ Admits the small requests of the queue at once against a lane of memory that the heavy requests cannot consume, and hands the rest of the queue a host without that lane. A request is small when it is no growth, upgrade, rebuild, elastic, quiet, prerequisite, lent or exclusive request and its least need (`minimumMegabytes`, else its fixed memory plus the least jobs, measured or forecast by the estimate that sized it) is at most `maximumRequestMegabytes`. Under a loan only the small requests of the borrower's own process are admitted, and they are paid from the borrower's grant, never from the host memory beside it: while the part of its reservation that it does not hold yet (`reservedMegabytes` less `observedMegabytes`), less what its own small grants in the lane already took, covers them. A small request is admitted (reason `light-lane`) in arrival order while the small grants the ledger already holds (grants of at most that size) plus the lane admissions of this round plus its need stay within `megabytes` and the pressure is not critical; it is never queued behind the head of the line, a barrier or a heavy wait, never beyond the machine ceiling (the lane shrinks to what the ceiling leaves after the grants that are not small), and it takes nothing from the memory of the heavy requests. The heavy requests see the host without the unused part of the lane, so no heavy grant ever consumes it. Grants that nest in a grant of an ancestor charge nothing and stay outside the lane, as they stay outside the budget. `undefined` only when the policy declares no lane (the lane is withheld from the heavy requests whether or not a small request asks). Pure; mirrors `light_lane` of the Rust decision library.
 * @see ../🧪️tests/🛤️light-lane/🟦️.ts */
export function hostLightLaneV1(policy:HostCapacityPolicyV1,host:HostSampleV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs?:number):Readonly<{decisions:readonly HostDecisionV1[];host:HostSampleV1;waiters:readonly HostWaiterV1[]}>|undefined{
 const lane=(policy as HostCapacityPolicyV1&{lightLane?:HostLightLaneV1}).lightLane;
 if(lane===undefined)return undefined;
 const need=hostLeastNeedV1;
 const small=(waiter:HostWaiterV1):boolean=>hostLightSmallV1(lane,ledger,waiter);
 const occupies=(grant:HostGrantV1):boolean=>hostLaneGrantV1(lane,grant)&&(nowMs===undefined||!hostResidentGrantV1(policy,grant,nowMs)),used=ledger.filter(occupies).reduce((sum,grant)=>sum+grant.reservedMegabytes,0);
 const ceiling=Math.floor(Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host)-hostInteractiveReserveMegabytesV1(policy,host))*policy.memory.budgetBasisPoints/10000),others=ledger.filter(grant=>grant.lentSinceMs===undefined&&!occupies(grant)).reduce((sum,grant)=>sum+grant.reservedMegabytes,0),room=Math.min(hostLightLaneMegabytesV1(lane,host),Math.max(0,ceiling-others));
 const borrowers=ledger.filter(hostLaneBorrowerV1),held=borrowers.length>0?0:used;
 const candidates=waiters.filter(small).sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs||(left.request.id<right.request.id?-1:left.request.id>right.request.id?1:0));
 const decisions:HostDecisionV1[]=[];let taken=0;const paid=new Map<number,number>(),covered=(pid:number):number=>borrowers.filter(grant=>grant.pid===pid).reduce((sum,grant)=>sum+Math.max(0,grant.reservedMegabytes-(grant.observedMegabytes??0)),0)-ledger.filter(grant=>grant.pid===pid&&!hostLaneBorrowerV1(grant)&&hostLaneGrantV1(lane,grant)).reduce((sum,grant)=>sum+grant.reservedMegabytes,0);
 for(const waiter of candidates){
  const megabytes=need(waiter.request),own=borrowers.some(grant=>grant.pid===waiter.pid);
  if(host.pressure!=="critical"&&(borrowers.length===0||own&&(paid.get(waiter.pid)??0)+megabytes<=covered(waiter.pid))&&held+taken+megabytes<=room){taken+=megabytes;if(own)paid.set(waiter.pid,(paid.get(waiter.pid)??0)+megabytes);decisions.push(Object.freeze({id:waiter.request.id,verdict:"admit",jobs:waiter.request.minimumJobs,reservedMegabytes:megabytes,reason:"light-lane" as const}));}
 }
 const admitted=new Set(decisions.map(row=>row.id));
 return Object.freeze({decisions:Object.freeze(decisions),host:Object.freeze({...host,availableMegabytes:Math.max(0,host.availableMegabytes-(borrowers.length>0?0:Math.max(0,room-held)))}),waiters:Object.freeze(waiters.filter(waiter=>!admitted.has(waiter.request.id)))});
}

function evaluateWithoutLaneV1(policy:HostCapacityPolicyV1,host:HostSampleV1,granted:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):HostEvaluationV1{
 const ledger=granted.filter(row=>row.nestedIn===undefined),plain=evaluateLentViewV1(policy,host,ledger,waiters,nowMs),lentIdle=lendIdleReservationsV1(policy,ledger,waiters,nowMs),stalled=stalledHostGrowthsV1(policy,ledger,waiters,nowMs),loaned=lendIdleToStalledGrowthV1(policy,lentIdle??ledger,waiters,nowMs)??lentIdle;
 if(loaned===undefined)return plain;
 const asking=new Set([...waiters.filter(waiter=>asksInteractiveV1(waiter)),...stalled].map(waiter=>waiter.request.id));
 if(!plain.decisions.some(row=>asking.has(row.id)&&row.verdict==="wait"))return plain;
 const second=evaluateLentViewV1(policy,host,loaned,waiters,nowMs),after=new Map(second.decisions.map(row=>[row.id,row] as const));
 const decisions=plain.decisions.map(row=>{const next=after.get(row.id)??row;return asking.has(row.id)?next:row.verdict==="admit"&&next.verdict!=="admit"?Object.freeze({id:row.id,verdict:"wait" as const,jobs:0,reservedMegabytes:0,reason:"queue-order" as const}):row.verdict==="admit"?next:row;});
 return Object.freeze({...second,decisions:Object.freeze(decisions)});
}

/** 🧮️ Decides for a separately paid graph owner: the plain queue decision, without lending a parent or idle batch reservation and without a graph plan borrowing the unrealized balance of another ramping grant or of its own process. Mirrors `evaluate_paid_graph` of the Rust decision library.
 * @see evaluateHostCapacityV1 */
export function evaluatePaidGraphHostCapacityV1(policy:HostCapacityPolicyV1,host:HostSampleV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):HostEvaluationV1{
 return decideHostCapacityV1(policy,host,shedIdleUnitPeaksV1(policy,ledger,waiters,nowMs),waiters,nowMs,false);
}

/** 🔨️ Whether the host carries the whole reservation of a serving grant again: the grant is quoted as an upgrade to its whole reservation among the waiters and the decision must admit it (the twin of `rebuild_carries`; the holder asks it while a rebuild marker waits).
 * @see ../🧪️tests/🔨️rebuild-wait/🔣️.json */
export function hostRebuildCarriesV1(policy:HostCapacityPolicyV1,host:HostSampleV1,grant:HostGrantV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):boolean{
 const request:HostRequestV1={id:grant.id,operation:grant.operation,priority:grant.priority??"batch",minimumJobs:grant.jobs,preferredJobs:grant.jobs,fixedMegabytes:grant.reservedMegabytes,perJobMegabytes:0,minimumMegabytes:grant.reservedMegabytes,cpuPerJob:Math.max(1,grant.cpu)};
 const quote:HostWaiterV1={request,arrivedAtMs:nowMs,pid:grant.pid,startMs:grant.startMs,upgrade:true};
 return evaluateHostCapacityV1(policy,host,ledger,[...waiters.filter(row=>row.request.id!==grant.id),quote],nowMs).decisions.find(row=>row.id===grant.id)?.verdict==="admit";
}

/** 🧯️ The decision a graph reservation may act on when it asks for more than it holds: an admission is never larger than the plain paid decision (`evaluatePaidGraphHostCapacityV1`, which lends nobody's unrealized balance), a paid decision that waits wins, and anything that is not an admission, or has no paid counterpart, is kept as it is. A pure function that every language ports as written.
 * @see ../🧪️tests/🧯️growth-overgrant/🟦️.ts */
export function settleGraphPlanDecisionV1(found:HostDecisionV1,paid:HostDecisionV1|undefined):HostDecisionV1{
 if(found.verdict!=="admit"||paid===undefined)return found;
 return paid.verdict!=="admit"||paid.reservedMegabytes<found.reservedMegabytes?paid:found;
}

const asksInteractiveV1=(waiter:HostWaiterV1):boolean=>waiter.request.priority==="interactive"&&waiter.upgrade!==true&&waiter.grow!==true&&waiter.request.elastic!==true&&waiter.request.quiet!==true&&waiter.rebuild===undefined;

/** 🪙️ Lends the idle retained reservations of batch grants to the interactive requests of the queue: a `batch` grant (or a grant of the operation `command`, which `repo capacity run --memory` books) that retains its reservation, holds less than `memory.rampIdleObservedBasisPoints` of it for `Protocol.idleLendAfterMilliseconds` (ten minutes: an agent job that was booked for hours and has not grown into it) is charged for the larger of `Protocol.idleLendKeepMegabytes` and `Protocol.idleLendKeepBasisPoints` of what it holds instead, for as long as an interactive request waits and only as much as the interactive requests need at their minimum (largest lender first, then by id); `undefined` when nothing is lent. A pure view: the lender keeps its grant and gets its reservation back as soon as no interactive request waits, or it stops being idle. A request that fitted the loan runs; the batch requests of the same round are admitted only when they were admitted without the loan too, so the loan is never spent by the batch queue.
 * @see evaluateHostCapacityV1
 * @see ../🧪️tests/🚑️priority/🐍️oracle/🐍️.py */
export function lendIdleReservationsV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly HostGrantV1[]|undefined{
 const rules=policy.memory;
 if(policy.wait.interactiveAhead!==true||rules.rampIdleObservedBasisPoints===undefined)return undefined;
 let wanted=waiters.filter(asksInteractiveV1).reduce((sum,waiter)=>sum+(waiter.request.minimumMegabytes??waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes),0);
 if(wanted<=0)return undefined;
 const lenders=ledger.flatMap(grant=>{
  const observed=grant.observedMegabytes;
  if(grant.lentSinceMs!==undefined||grant.retainReservation!==true||grant.quiet===true||grant.holder!==undefined||grant.operation==="graph-plan"||!["batch","background","speculative"].includes(grant.priority??(grant.operation==="command"?"batch":"interactive")))return[];
  if(typeof observed!=="number"||nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(protocol.idleLendAfterMilliseconds as number)||observed*10000>=grant.reservedMegabytes*rules.rampIdleObservedBasisPoints!)return[];
  const keep=Math.min(grant.reservedMegabytes,Math.max(protocol.idleLendKeepMegabytes as number,Math.ceil(observed*(protocol.idleLendKeepBasisPoints as number)/10000)));
  return grant.reservedMegabytes>keep?[{grant,lendable:grant.reservedMegabytes-keep}]:[];
 }).sort((left,right)=>right.lendable-left.lendable||(left.grant.id<right.grant.id?-1:left.grant.id>right.grant.id?1:0));
 const taken=new Map<string,number>();
 for(const {grant,lendable} of lenders){if(wanted<=0)break;const part=Math.min(lendable,wanted);taken.set(grant.id,part);wanted-=part;}
 return taken.size===0?undefined:Object.freeze(ledger.map(grant=>taken.has(grant.id)?Object.freeze({...grant,reservedMegabytes:grant.reservedMegabytes-taken.get(grant.id)!}):grant));
}

/** ⛓️ The growths of live parents that waited `wait.deadlockMilliseconds` for memory: the waiters that can close a wait-for cycle, because the parent they grow holds the locks (a shared build directory) that other grants of the ledger wait on while those still book memory they cannot use. `[]` without the rule.
 * @see lendIdleToStalledGrowthV1
 * @see ../🧪️tests/⛓️growth-loan/🟦️.ts */
export function stalledHostGrowthsV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly HostWaiterV1[]{
 const limit=policy.wait.deadlockMilliseconds;
 return limit===undefined?[]:waiters.filter(waiter=>hostGrowthOfV1(ledger,waiter)!==undefined&&nowMs-waiter.arrivedAtMs>=limit);
}

/** ⛓️ Whether a grant is blocked behind others: its tree held under `memory.idle.releaseBasisPoints` (else `observedBasisPoints`) of its reservation for `wait.deadlockMilliseconds` (its idle clock `lowSinceMs`), so nothing it runs grows, and it is neither a quiet grant, a graph plan, a farm member, a holder child nor lent. Such a grant is what a build blocked on a lock of another run looks like to the ledger: a cargo that waits on the shared build directory keeps its reservation, the measured unit peak included, and observes a few hundred MB. */
export function blockedHostGrantV1(policy:HostCapacityPolicyV1,grant:HostGrantV1,nowMs:number):boolean{
 const rules=policy.memory.idle,limit=policy.wait.deadlockMilliseconds,observed=grant.observedMegabytes;
 return rules!==undefined&&limit!==undefined&&grant.lowSinceMs!==undefined&&typeof observed==="number"&&nowMs-grant.lowSinceMs>=limit&&observed*10000<grant.reservedMegabytes*(rules.releaseBasisPoints??rules.observedBasisPoints)
  &&grant.lentSinceMs===undefined&&grant.quiet!==true&&grant.holder===undefined&&grant.operation!=="graph-plan"&&grant.label!=="graph-farm"&&hostGrowthParentV1(grant.label)===undefined;
}

/** ⛓️ Breaks a wait-for cycle from the charges of its blocked holders: while a growth of a live parent is stalled (`stalledHostGrowthsV1`), every blocked grant ({@link blockedHostGrantV1}) outside the family of the stalled parents is booked at what it measurably holds (rounded up) instead of its reservation and unit peak, because it cannot use more until the parent that holds its lock ends, and the parent ends only after its growth. Of the stalled parents that are blocked themselves (every unit they run waits for growth) one keeps its booking, the one whose growth is prioritised, else the oldest; the others are booked at what they hold too, so that the one can go on. Without it, nine cargos of one build directory deadlocked: the growth waited for 4974 MB, the eight others held 1.5 to 2.4 GB each at 300 MB observed, and the lock holder was the growth waiter. A pure view like {@link lendIdleReservationsV1}: the holder gets its booking back at the next round that has no stalled growth, or when its tree grows. `undefined` when nothing is lent.
 * @see ../🧪️tests/⛓️growth-loan/🟦️.ts
 * @see ./🤲️lend/🦀️.rs (`growth_loan`) */
export function lendIdleToStalledGrowthV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly HostGrantV1[]|undefined{
 const stalled=stalledHostGrowthsV1(policy,ledger,waiters,nowMs);
 if(stalled.length===0)return undefined;
 const parents=new Set(stalled.map(waiter=>hostGrowthOfV1(ledger,waiter)!));
 const [winner,...losers]=[...new Set(stalled.filter(waiter=>ledger.some(grant=>grant.id===hostGrowthOfV1(ledger,waiter)&&blockedHostGrantV1(policy,grant,nowMs))).sort((left,right)=>Number(left.request.priority!=="top")-Number(right.request.priority!=="top")||left.arrivedAtMs-right.arrivedAtMs||(left.request.id<right.request.id?-1:1)).map(waiter=>hostGrowthOfV1(ledger,waiter)!))];
 if(winner!==undefined)for(const loser of losers)parents.delete(loser);
 let lent=false;
 const view=ledger.map(grant=>{
  if(parents.has(grant.id)||!blockedHostGrantV1(policy,grant,nowMs)||Math.ceil(grant.observedMegabytes!)>=grant.reservedMegabytes)return grant;
  lent=true;return Object.freeze({...grant,reservedMegabytes:Math.ceil(grant.observedMegabytes!)});
 });
 return lent?Object.freeze(view):undefined;
}

/** ⛓️ The wait-for cycles of the ledger, for `repo capacity status` and `repo doctor`: a growth of a live parent that waited `wait.deadlockMilliseconds` ({@link stalledHostGrowthsV1}) beside the blocked grants ({@link blockedHostGrantV1}) that book memory while they wait for the lock of that parent, with what each observes and is charged; `[]` when no growth is stalled or nothing is blocked behind it. The decision breaks every cycle it reports ({@link lendIdleToStalledGrowthV1}); a cycle that stays in the report for longer than a round means the break did not fit the memory the host has.
 * @see ./🦀️.rs (`wait_for_cycles`) */
export function hostWaitForCyclesV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):readonly HostWaitForCycleV1[]{
 return stalledHostGrowthsV1(policy,ledger,waiters,nowMs).flatMap(waiter=>{
  const parent=hostGrowthOfV1(ledger,waiter)!,blocked=ledger.filter(grant=>grant.id!==parent&&blockedHostGrantV1(policy,grant,nowMs)).map(grant=>Object.freeze({id:grant.id,pid:grant.pid,operation:grant.operation,reservedMegabytes:grant.reservedMegabytes,observedMegabytes:grant.observedMegabytes!,chargedMegabytes:Math.floor(committedHostMegabytesV1(policy,grant,nowMs))}));
  const request=waiter.request,sum=(field:"chargedMegabytes"|"observedMegabytes")=>blocked.reduce((total,grant)=>total+grant[field],0);
  return blocked.length===0?[]:[Object.freeze({waiter:request.id,parent,waitedMilliseconds:nowMs-waiter.arrivedAtMs,needMegabytes:request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,blockedChargedMegabytes:sum("chargedMegabytes"),blockedObservedMegabytes:sum("observedMegabytes"),blocked:Object.freeze(blocked)})];
 });
}

/** ⛓️ One wait-for cycle of {@link hostWaitForCyclesV1}. */
export type HostWaitForCycleV1=Readonly<{waiter:string;parent:string;waitedMilliseconds:number;needMegabytes:number;blockedChargedMegabytes:number;blockedObservedMegabytes:number;blocked:readonly Readonly<{id:string;pid:number;operation:string;reservedMegabytes:number;observedMegabytes:number;chargedMegabytes:number}>[]}>;

function evaluateLentViewV1(policy:HostCapacityPolicyV1,host:HostSampleV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number):HostEvaluationV1{
 const view=lendHostHoldersV1(policy,ledger,waiters,nowMs);
 if(view.lentWaiters.length===0)return decideHostCapacityV1(policy,host,view.ledger,view.waiters,nowMs);
 const free=Object.freeze({...host,availableMegabytes:host.totalMegabytes}),unpriced=Object.freeze(view.ledger.map(grant=>Object.freeze({...grant,reservedMegabytes:0,observedMegabytes:0})));
 const lent=decideHostCapacityV1(policy,free,unpriced,view.lentWaiters,nowMs).decisions.map(row=>{const worth=view.lent.get(row.id)!;return row.verdict==="admit"?Object.freeze({...row,reservedMegabytes:worth.fixedMegabytes+row.jobs*worth.perJobMegabytes,reason:"lent" as const}):row;});
 const taken=new Map<string,number>(),started=lent.filter(row=>row.verdict==="admit").map(row=>{
  const waiter=waiters.find(each=>each.request.id===row.id)!,holder=view.lent.get(row.id)!.holder;taken.set(holder,(taken.get(holder)??0)+row.reservedMegabytes);
  return Object.freeze({id:row.id,operation:waiter.request.operation,...waiter.request.exclusiveKey===undefined?{}:{exclusiveKey:waiter.request.exclusiveKey},jobs:row.jobs,cpu:row.jobs*waiter.request.cpuPerJob,reservedMegabytes:row.reservedMegabytes,admittedAtMs:nowMs,observedMegabytes:null,pid:waiter.pid,...waiter.startMs===undefined?{}:{startMs:waiter.startMs},bootAtMs:0,holder,...waiter.session===undefined?{}:{session:waiter.session}}) as HostGrantV1;
 });
 const evaluation=decideHostCapacityV1(policy,host,[...view.ledger.map(grant=>taken.has(grant.id)?Object.freeze({...grant,reservedMegabytes:Math.max(0,grant.reservedMegabytes-taken.get(grant.id)!)}):grant),...started],view.waiters,nowMs);
 return Object.freeze({...evaluation,decisions:Object.freeze([...lent,...evaluation.decisions])});
}

/** 💳️ The memory a grant commits against the admission budget. */
export function committedHostMegabytesV1(policy:HostCapacityPolicyV1,grant:HostGrantV1,nowMs:number,reservation?:number,resident:number|null=grant.observedMegabytes):number{
 if(grant.footprintUnknown===true)return grant.reservedMegabytes;
 const ramping=grant.quiet!==true&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(grant.rampMilliseconds??policy.memory.rampMilliseconds),retained=retainsHostReservationV1(grant);
 const booked=reservation??(retained?chargedHostMegabytesV1(policy,grant,nowMs):ramping?keptHostMegabytesV1(policy,grant,nowMs):unitPeakHostMegabytesV1(policy,grant));
 return retained||ramping?Math.max(booked,resident??0):Math.max(resident??unobservedHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes,unitPeakHostMegabytesV1(policy,grant));
}

/** 🔒️ Whether a rebuild request of the holder of a grant is carried by that grant itself: its jobs stay the same and the request does not exceed the reservation the grant row still books. A run never gives back its reservation between the passes of its build (the elastic charge and the idle charge only let others use what it does not resident-hold now, they never take the booking away), so such a rebuild is admitted unchanged instead of waiting in the fair queue for memory it already holds.
 * @see ../🧪️tests/🔒️rebuild-keeps-reservation.test.ts */
export function hostRebuildKeepsReservationV1(waiter:Pick<HostWaiterV1,"rebuild">,booked:Pick<HostGrantV1,"jobs"|"reservedMegabytes">|undefined,jobs:number,needMegabytes:number):boolean{
 return waiter.rebuild!==undefined&&booked!==undefined&&booked.jobs===jobs&&needMegabytes<=booked.reservedMegabytes;
}

/** 🗜️ The memory the compressor and the swap hold together (megabytes, whole): the one measure of the backing-store pressure that the gate (`admissionHostV1`, `pressureCharge.backingBasisPoints`) and the memory warden (its ownership denominator, `ownershipHostWardenV1`) both read, so neither admits or cancels by another model. A pure function that every language ports as written.
 * @see ./🦀️.rs (`backing_pressure`) */
export function hostBackingPressureMegabytesV1(host:Readonly<{compressedMegabytes?:number|null;swapUsedMegabytes?:number|null}>):number{
 return Math.round(host.compressedMegabytes??0)+Math.round(host.swapUsedMegabytes??0);
}

/** 🧮️ The sample as admission reads it, never more generous than the memory warden (and never more severe than `pressureCharge.maximumBasisPoints` of the physical memory, so parked swap and compressed pages of a long-running host never read as no memory at all): it takes back the memory the sampler credited as available for the compressor's pages beyond what `memory.pressureCharge.compressedBasisPoints` allows (the sampler adds `compressedReclaimBasisPoints` of them while the pressure is normal, except on darwin, where it adds none and nothing is taken back; counted fully, none of them is spare), and counts the share `swapBasisPoints` of the swap in use above `swapToleratedBasisPoints` of the physical memory as occupied: those pages return as soon as their owners run. The taken megabytes lower the available memory and raise the unmanaged memory alike (never below 0 available); the warden still judges the sampled available memory plus its swap room, so admission refuses before the warden cancels. Unchanged without the policy rule. A pure function that every language ports as written.
 * @see ../🧪️tests/🪨️unit-peak/🟦️.ts
 * @see ./🦀️.rs (`admission_host`) */
export function admissionHostV1(policy:HostCapacityPolicyV1,host:HostSampleV1):HostSampleV1{
 const rules=policy.memory.pressureCharge;
 if(rules===undefined)return host;
 const compressed=host.compressedMegabytes??0,reclaim=policy.memory.compressedReclaimBasisPoints,credited=host.pressure==="normal"&&host.platform!=="darwin"&&reclaim!==undefined?Math.floor(compressed*reclaim/10000):0,allowed=Math.floor(compressed*(10000-rules.compressedBasisPoints)/10000);
 const swapped=rules.backingBasisPoints===undefined?Math.floor(Math.max(0,(host.swapUsedMegabytes??0)-Math.floor(host.totalMegabytes*rules.swapToleratedBasisPoints/10000))*rules.swapBasisPoints/10000):Math.max(0,hostBackingPressureMegabytesV1(host)-Math.floor(host.totalMegabytes*rules.backingBasisPoints/10000)),ceiling=rules.maximumBasisPoints===undefined?Infinity:Math.floor(host.totalMegabytes*rules.maximumBasisPoints/10000),taken=Math.min(host.availableMegabytes,Math.max(0,credited-allowed)+swapped,ceiling);
 return taken<=0?host:Object.freeze({...host,availableMegabytes:host.availableMegabytes-taken,...host.unmanagedMegabytes===undefined?{}:{unmanagedMegabytes:host.unmanagedMegabytes+taken}});
}

/** 🧾️ The two deductions between the sampled available memory and the spare memory besides the floor, as the decision takes them (and no print may hide): `laneMegabytes` kept free for the small requests of the light lane (`lightLane` of the policy, 0 without one) and `chargeMegabytes` the pressure charge takes for compressed and swapped pages (`memory.pressureCharge`, at most `maximumBasisPoints` of the memory). Neither is the floor: spare = available - floor - lane - charge - unrealized, or the managed budget when that is tighter. A pure function that every language ports as written.
 * @see admissionHostV1
 * @see hostLightLaneV1
 * @see ../🧪️tests/💸️spare-arithmetic/🟦️.test.ts */
export function hostSpareTermsV1(policy:HostCapacityPolicyV1,host:HostSampleV1,ledger:readonly HostGrantV1[],nowMs?:number):Readonly<{laneMegabytes:number;chargeMegabytes:number}>{
 const laned=hostLightLaneV1(policy,host,ledger.filter(row=>row.nestedIn===undefined),[],nowMs)?.host??host;
 return Object.freeze({laneMegabytes:host.availableMegabytes-laned.availableMegabytes,chargeMegabytes:laned.availableMegabytes-admissionHostV1(policy,laned).availableMegabytes});
}

/** 🌊️ Whether the host's swap is a reason to wait: swap that is merely occupied never is (a long-running host parks cold pages there for days and a gate that refused on occupancy would never admit again), only swap that is worked while memory is short: the pages swapped in and out per second reach `activeBasisPointsPerSecond` of the host's memory while the occupied swap is above `ceilingBasisPoints` of it and the memory the host can still give out is below `shortBasisPoints` of it (`swap`), or the traffic alone exceeds `outBasisPointsPerSecond` of the memory per second (`swap-activity`: the disk is saturated whatever the free memory says). Every threshold is a share of the host's memory, so a 16 GB and a 64 GB host judge the same state alike.
 * @see decideHostCapacityV1 */
export function hostSwapStopV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes"|"availableMegabytes"|"swapUsedMegabytes"|"swapOutMegabytesPerSecond">):"swap"|"swap-activity"|undefined{
 const rate=host.swapOutMegabytesPerSecond;
 if(rate===null)return undefined;
 const rules=policy.swap,total=host.totalMegabytes,swapping=rate*10000>=total*rules.activeBasisPointsPerSecond,short=host.availableMegabytes*10000<total*rules.shortBasisPoints,crowded=host.swapUsedMegabytes!==null&&host.swapUsedMegabytes*10000>total*rules.ceilingBasisPoints;
 return crowded&&swapping&&short?"swap":rate*10000>total*rules.outBasisPointsPerSecond?"swap-activity":undefined;
}

/** 🗿️ The memory that grants of persistent operations (`wait.persistentOperations`, a resident service) hold: such a grant never releases by design, so a head of the line cannot count it as reachable. The sum, over the live grants of those operations, of what their tree holds (their reservation while unobserved). `0` without the setting. A pure function that every language ports as written.
 * @see ../🧪️tests/🗿️persistent-holder/🟦️.ts
 * @see ./🎫️queue/🦀️.rs (`persistent_megabytes`) */
export function hostPersistentMegabytesV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[]):number{
 const names=policy.wait.persistentOperations;
 return names===undefined?0:ledger.reduce((sum,grant)=>sum+(grant.lentSinceMs===undefined&&names.includes(grant.operation)?grant.observedMegabytes??grant.reservedMegabytes:0),0);
}

/** 🧾️ The memory every reader of the ledger charges a running grant, one view for the decision and for the lane budget: what a grant books (`reservationOf`), what it holds resident (`residentOf`), what it still has to realize (`unrealizedOf`) and what the ledger charges it (`committedOf`, `fairCommittedOf`), as of the sample `host` and the clock. Nested grants and lent grants charge nothing here, exactly as the decision treats them.
 * @see ../🧪️tests/🏧️lane-charge/🟦️.ts */
export function hostChargeViewV1(policy:HostCapacityPolicyV1,host:HostSampleV1,granted:readonly HostGrantV1[],nowMs:number){
 const ledger=granted.filter(row=>row.nestedIn===undefined),active=ledger.filter(grant=>grant.lentSinceMs===undefined);
 const share=Math.max(0,Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host))-Math.max(host.unmanagedMegabytes??0,hostInteractiveReserveMegabytesV1(policy,host)));
 const ramping=(grant:HostGrantV1)=>grant.quiet!==true&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(grant.rampMilliseconds??policy.memory.rampMilliseconds);
 const idleAtGate=(grant:HostGrantV1)=>hostIdleAtGateV1(policy,grant,nowMs);
 const pastPeak=(grant:HostGrantV1)=>policy.memory.elastic!==undefined&&typeof grant.peakMegabytes==="number"&&typeof grant.observedMegabytes==="number"&&grant.observedMegabytes*10000<grant.peakMegabytes*policy.memory.elastic.planPeakKeepBasisPoints;
 const bookedOf=(grant:HostGrantV1,base:number)=>grant.operation==="graph-plan"&&!pastPeak(grant)&&typeof grant.wantedMegabytes==="number"&&grant.wantedMegabytes>grant.reservedMegabytes&&(policy.memory.settledAfterMilliseconds===undefined||nowMs-(grant.resumedAtMs??grant.admittedAtMs)<policy.memory.settledAfterMilliseconds)?Math.max(base,Math.min(grant.wantedMegabytes,share)):base;
 const reservationOf=(grant:HostGrantV1)=>grant.footprintUnknown===true?grant.reservedMegabytes:bookedOf(grant,retainsHostReservationV1(grant)?chargedHostMegabytesV1(policy,grant,nowMs):ramping(grant)?keptHostMegabytesV1(policy,grant,nowMs):unitPeakHostMegabytesV1(policy,grant));
 const retainBounded=(grant:HostGrantV1,raw:number)=>grant.operation==="graph-plan"&&retainsHostReservationV1(grant)&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)>=policy.memory.rampMilliseconds+GRAPH_PLAN_RETAIN_BOUND_MILLISECONDS_V1?Math.min(raw,Math.floor((grant.observedMegabytes??0)*GRAPH_PLAN_RETAIN_UNREALIZED_BASIS_POINTS_V1/10000)):raw;
 const aheadOf=(grant:HostGrantV1,raw:number,held:number)=>{const look=policy.memory.rampLookaheadMilliseconds;if(look===undefined||!ramping(grant)||grant.rebuildScopeMode==="fixed-retained")return raw;const ramp=grant.rampMilliseconds??policy.memory.rampMilliseconds,age=nowMs-(grant.resumedAtMs??grant.admittedAtMs);return Math.min(raw,Math.max(0,Math.ceil(reservationOf(grant)*Math.min(age+look,ramp)/ramp)-held));};
 const credits=observedTreeCreditsV1(active,reservationOf),residentOf=(grant:HostGrantV1)=>credits.get(grant)??grant.observedMegabytes;
 const unrealizedOf=(grant:HostGrantV1)=>{if(grant.footprintUnknown===true)return grant.reservedMegabytes;const held=residentOf(grant)??grant.residentMegabytes??0;return retainBounded(grant,aheadOf(grant,Math.max(0,reservationOf(grant)-held),held));};
 const committedOf=(grant:HostGrantV1)=>committedHostMegabytesV1(policy,grant,nowMs,reservationOf(grant),residentOf(grant));
 const fairCommittedOf=(grant:HostGrantV1)=>committedHostMegabytesV1(policy,grant,nowMs,reservationOf(grant));
 const freedOf=(grant:HostGrantV1)=>Math.max(0,Math.min(committedOf(grant),(residentOf(grant)??grant.residentMegabytes??0)+unrealizedOf(grant)));
 const releaseOf=(grant:HostGrantV1):HostBackfillReleaseV1[]=>{const end=hostBackfillGrantEndMillisecondsV1(policy,grant);return end===undefined||end<=nowMs?[]:[{endsAtMs:end,megabytes:freedOf(grant)}];};
 return Object.freeze({host,ledger,active,ramping,idleAtGate,reservationOf,residentOf,unrealizedOf,committedOf,fairCommittedOf,freedOf,releaseOf});
}

/** 🧮️ The decision proper on the view `evaluateHostCapacityV1` hands it: a pure function of its arguments that knows nothing of holders. With `wait.interactiveAhead` a request that asked as interactive (never a batch request that aged into the class) is not held behind the head of the line or the barrier of batch requests, aged or not (the readiness stage commands of a worker that is also a dev workstation waited for hours behind agent jobs that hold retained reservations): it needs only the memory to fit beside what runs, so nothing is overcommitted. A request of the `lent` class (the work of another machine) backfills: it waits behind the local queue only while it would take memory that the head of that queue needs once the host is drained (the first local request that waits, and the head of the line when that is another one; the requests behind it run after it, so their needs are never added up, and a local request that can never fit this host, its least need above the memory within the budget, does not count, so it never blocks lending), and all lent work together, what runs already and what this round admits, never takes more than that remainder, so the head never waits for a lent unit to end.
 * @see ../🧪️tests/🧳️lent-backfill/🐍️.py
 * @see evaluateHostCapacityV1 */
export function decideHostCapacityV1(policy:HostCapacityPolicyV1,sampled:HostSampleV1,granted:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number,planLoans:boolean=true):HostEvaluationV1{
 const host=admissionHostV1(policy,sampled),ledger=granted.filter(row=>row.nestedIn===undefined),floor=hostFloorMegabytesV1(policy,host),rampSlots=hostRampSlotsV1(policy,host),cap=Math.max(0,host.totalMegabytes-floor),unmanaged=Math.max(host.unmanagedMegabytes??0,hostInteractiveReserveMegabytesV1(policy,host)),sessionCap=hostSessionCapMegabytesV1(policy,host),share=Math.max(0,cap-unmanaged);
 const {ramping,active,idleAtGate,reservationOf,residentOf,unrealizedOf,committedOf,fairCommittedOf,freedOf,releaseOf}=hostChargeViewV1(policy,host,ledger,nowMs);
 const managedTrees=new Map<string,number>();
 for(const grant of active){const key=observedTreeKeyV1(grant);if(key!==undefined)managedTrees.set(key,Math.max(grant.observedMegabytes??0,managedTrees.get(key)??0));}
 const unrealized=active.reduce((sum,grant)=>sum+unrealizedOf(grant),0),committed=active.reduce((sum,grant)=>sum+committedOf(grant),0);
 const observed=host.availableMegabytes-floor-unrealized,budget=Math.floor(share*policy.memory.budgetBasisPoints/10000)-committed,binding=budget<observed?"budget" as const:"available" as const;
 let reclaimObserved=0,reclaimBudget=0;
 if(waiters.some(waiter=>waiter.request.install===true))for(const grant of active){
  if(grant.footprintUnknown===true)continue;
  reclaimObserved+=unrealizedOf(grant);
  if(grant.observedMegabytes===null)reclaimBudget+=committedOf(grant);
 }
 let roomObserved=observed,roomBudget=budget,unmanagedPending=unmanaged;
 const headroom=Math.min(observed,budget),ledgerCpu=active.filter(grant=>idleHostMegabytesV1(policy,grant,nowMs)===undefined).reduce((sum,grant)=>sum+grant.cpu,0),ceiling=policy.load.perCoreCeiling*host.cores;
 let loadRoom=host.load===null&&ledgerCpu===0?Infinity:ceiling-Math.max(host.load??0,ledgerCpu);
 const reportedLoadRoom=loadRoom===Infinity?null:loadRoom;
 const soft=softHostReasonV1(policy,host);
 const hard:HostReasonV1|undefined=host.pressure==="critical"?"pressure-critical":hostSwapStopV1(policy,host)??((host.wardenHeldSubjects??0)>0?"warden-held":undefined);
 const persistent=hostPersistentMegabytesV1(policy,ledger),drainedRoom=Math.min(host.availableMegabytes+observedTreeTotalsV1(ledger),host.totalMegabytes)-floor-persistent,drainedBudget=Math.floor(share*policy.memory.budgetBasisPoints/10000)-persistent;
 const promoted=new Set<string>(),aged=waiters.map(waiter=>waiter.request.priority==="batch"&&nowMs-waiter.arrivedAtMs>=policy.wait.agingMilliseconds&&promoted.add(waiter.request.id)?Object.freeze({...waiter,request:Object.freeze({...waiter.request,priority:"interactive" as const})}):waiter);
 const isGrowth=(waiter:HostWaiterV1):boolean=>hostGrowthOfV1(ledger,waiter)!==undefined,sessionOf=new Map(waiters.map(waiter=>[waiter.request.id,waiter.session] as const));
 const growing=new Set(waiters.filter(waiter=>waiter.upgrade===true).map(waiter=>waiter.request.id)),heldNeeds=new Map<string,number>(),lentHeld=active.reduce((sum,grant)=>sum+(grant.priority==="lent"?committedOf(grant):0),0),decisions:HostDecisionV1[]=[],heads:{bypasses:number}[]=[],sessions=new Set<string>();let blocked=false,reserved=false,planBarrier=false,planGrowthWaits=false,waits=false,lentTaken=0,heavyTaken=false,admitted=0,own=ledgerCpu,softLeft=policy.memory.quietSoftStopGrants-active.filter(grant=>grant.quiet===true).length,rampers=active.filter(grant=>grant.rampSlot===true&&ramping(grant)&&!idleAtGate(grant)).length,quietLeft=policy.memory.maximumQuiet-active.filter(grant=>grant.quiet===true).length;
 const charged=active.map(grant=>({id:grant.id,operation:grant.operation,observedMegabytes:grant.observedMegabytes,session:grant.session,reservedMegabytes:fairCommittedOf(grant)})),topOrder=orderHostWaitersV1(aged.filter(waiter=>waiter.rebuild===undefined||waiter.upgrade===true&&ledger.some(grant=>grant.id===waiter.request.id&&grant.rebuildScope===waiter.rebuild)),charged,waiter=>nowMs-waiter.arrivedAtMs>=policy.wait.agingMilliseconds),ordered=[...topOrder].sort((left,right)=>Number(isGrowth(right))-Number(isGrowth(left)));
 let barrier:{extra:number;soft:boolean;interactive:boolean;aged:boolean;head:{need:number;waited:number}|"strict"}|undefined,backfilling=false;const easyOn=policy.wait.backfillMarginBasisPoints!==undefined,backfillOn=easyOn||policy.wait.backfill!==undefined,pendingReleases:HostBackfillReleaseV1[]=[];const backfillBound=hostBackfillBoundMillisecondsV1(policy,ledger),reserveEndOf=(headMegabytes:number):number=>hostReservationEndMillisecondsV1(policy,policy.wait.farHeadBasisPoints!==undefined&&Math.min(observed,budget)*10000<headMegabytes*policy.wait.farHeadBasisPoints);
 const headAfter=policy.wait.headOfLineMilliseconds,queuedSince=(waiter:HostWaiterV1):number=>waiter.request.queuedSinceMs??waiter.arrivedAtMs;
 const relaxedOf=(waiter:HostWaiterV1):boolean=>waiter.request.floorMegabytes!==undefined&&waiter.request.minimumMegabytes!==undefined&&waiter.request.floorMegabytes<waiter.request.minimumMegabytes&&(nowMs-queuedSince(waiter)>=Math.max(headAfter??60000,waiter.request.expectedMilliseconds??0)||Math.min(drainedRoom,drainedBudget)<waiter.request.minimumMegabytes);
 const minimumOf=(waiter:HostWaiterV1):number|undefined=>{const least=relaxedOf(waiter)?waiter.request.floorMegabytes:waiter.request.minimumMegabytes;return least===undefined?undefined:Math.min(least,waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes);};
 const occupied=new Map(ledger.flatMap(grant=>grant.exclusiveKey===undefined?[]:[[grant.exclusiveKey,grant.id] as const]));
 const occupiedByOther=(request:HostRequestV1):boolean=>{
  const owner=request.exclusiveKey===undefined?undefined:occupied.get(request.exclusiveKey);
  return owner!==undefined&&owner!==request.id;
 };
 const horizonOf=(rule:HostBackfillPolicyV1,head:{need:number;waited:number},request:HostRequestV1,least:number,room:number):Readonly<{cap:number;horizon:true}>|undefined=>{
  const since=nowMs-head.waited,taken=decisions.reduce((sum,row)=>sum+(row.verdict==="admit"?row.reservedMegabytes:0),0),ahead=ledger.reduce((sum,grant)=>sum+(grant.quiet!==true&&grant.admittedAtMs>=since?committedOf(grant):0),0)+taken,coldAhead=ledger.filter(grant=>grant.quiet!==true&&grant.admittedAtMs>=since&&grant.durationMilliseconds===undefined).length+decisions.filter(row=>row.verdict==="admit"&&waiters.some(waiter=>waiter.request.id===row.id&&waiter.request.durationMilliseconds===undefined)).length;
  const found=hostBackfillV1(rule,{needMegabytes:head.need,spareMegabytes:Math.max(0,room+taken),drainedMegabytes:Math.max(0,Math.min(drainedRoom,drainedBudget)),backfilledMegabytes:ahead,candidateMegabytes:least,coldAhead,...request.durationMilliseconds===undefined?{}:{candidateDurationMilliseconds:request.durationMilliseconds},...request.priorDurationMilliseconds===undefined?{}:{candidatePriorMilliseconds:request.priorDurationMilliseconds},running:active.map(grant=>({megabytes:freedOf(grant),ageMilliseconds:Math.max(0,nowMs-(grant.resumedAtMs??grant.admittedAtMs)),...grant.durationMilliseconds===undefined?{}:{durationMilliseconds:grant.durationMilliseconds}}))});
  return found.admit?Object.freeze({cap:Infinity,horizon:true as const}):undefined;
 };
 const easyOf=(head:{need:number;waited:number},request:HostRequestV1,least:number,room:number):Readonly<{cap:number;horizon?:true}>|undefined=>{if(policy.wait.backfill!==undefined)return horizonOf(policy.wait.backfill,head,request,least,room);const shadow=hostBackfillShadowV1(nowMs,room,head.need,[...active.flatMap(releaseOf),...pendingReleases]),found=shadow===undefined?undefined:hostBackfillVerdictV1(policy,shadow,{nowMs,needMegabytes:least,...request.expectedMilliseconds===undefined?{}:{expectedMilliseconds:request.expectedMilliseconds},headWaitedMilliseconds:head.waited});return found??(hostBackfillAllowanceV1(policy,{...request.expectedMilliseconds===undefined?{}:{expectedMilliseconds:request.expectedMilliseconds},headWaitedMilliseconds:head.waited})?Object.freeze({cap:Infinity}):undefined);};
 const slotted=new Set(policy.operations.filter(row=>row.slotMegabytes!==undefined).map(row=>row.name)),operationOf=new Map(waiters.map(waiter=>[waiter.request.id,waiter.request.operation] as const));
 const slotsLimited=(waiter:HostWaiterV1):boolean=>{
  const request=waiter.request,slots=hostRunSlotsV1(policy,host,request.operation);
  if(slots===undefined||request.quiet===true||request.elastic===true||request.prerequisite===true||waiter.rebuild!==undefined||isGrowth(waiter)||waiter.upgrade===true||waiter.grow===true)return false;
  const running=active.filter(grant=>grant.id!==request.id&&grant.quiet!==true&&slotted.has(grant.operation)),admitted=decisions.filter(row=>row.verdict==="admit"&&row.id!==request.id&&slotted.has(operationOf.get(row.id)??"")),count=running.length+admitted.length;
  if(count>=slots)return true;
  const held=running.reduce((sum,grant)=>sum+Math.max(grant.observedMegabytes??0,grant.reservedMegabytes),0)+admitted.reduce((sum,row)=>sum+row.reservedMegabytes,0);
  return count>0&&held+policy.operations.find(row=>row.name===request.operation)!.slotMegabytes!>hostRunRoomMegabytesV1(policy,host);
 };
 const sessionLimited=(waiter:HostWaiterV1):boolean=>{
  const request=waiter.request;
  if(waiter.session===undefined||sessionCap===undefined||nowMs-waiter.arrivedAtMs>=policy.wait.agingMilliseconds||waiter.rebuild!==undefined||isGrowth(waiter)||request.elastic||waiter.upgrade===true||waiter.grow===true)return false;
  const holds=(session:string,id:string)=>active.reduce((sum,grant)=>sum+(grant.session===session&&grant.id!==id?fairCommittedOf(grant):0),0)+decisions.reduce((sum,row)=>sum+(row.verdict==="admit"&&row.id!==id&&sessionOf.get(row.id)===session?row.reservedMegabytes:0),0),least=(each:HostRequestV1)=>Math.min(each.minimumMegabytes??each.fixedMegabytes+each.minimumJobs*each.perJobMegabytes,cap),holding=holds(waiter.session,request.id);
   const competed=ordered.some(other=>other.session!==undefined&&other.session!==waiter.session&&other.request.priority!=="lent"&&other.upgrade!==true&&other.grow!==true&&other.request.elastic!==true&&!decisions.some(row=>row.id===other.request.id&&row.verdict==="admit")&&(holds(other.session,other.request.id)===0||holds(other.session,other.request.id)+least(other.request)<=sessionCap)&&least(other.request)<=Math.min(roomObserved,roomBudget));
  return competed&&(active.some(grant=>grant.session===waiter.session&&grant.id!==request.id)||holding>0)&&holding+least(request)>sessionCap;
 };
 const topFitsMachine=(waiter:HostWaiterV1):boolean=>(minimumOf(waiter)??waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes)<=Math.floor(cap*policy.memory.budgetBasisPoints/10000);
 const headable=(waiter:HostWaiterV1):boolean=>!occupiedByOther(waiter.request)&&hostClassRuleV1(waiter.request.priority).headsLine&&waiter.request.quiet!==true&&waiter.request.elastic!==true&&waiter.upgrade!==true&&waiter.grow!==true&&waiter.rebuild===undefined&&(!isGrowth(waiter)||waiter.request.priority==="top")&&!sessionLimited(waiter),tops=topOrder.filter(waiter=>waiter.request.priority==="top"&&headable(waiter)&&topFitsMachine(waiter)),starvedTops=tops.filter(waiter=>nowMs-queuedSince(waiter)>=policy.wait.agingMilliseconds),head=starvedTops.sort((left,right)=>queuedSince(left)-queuedSince(right))[0]??tops[0]??(headAfter===undefined?undefined:ordered.filter(waiter=>headable(waiter)&&nowMs-queuedSince(waiter)>=headAfter).sort((left,right)=>queuedSince(left)-queuedSince(right))[0]),headNeed=head===undefined?0:Math.min(minimumOf(head)??head.request.fixedMegabytes+head.request.minimumJobs*head.request.perJobMegabytes,cap),line=head!==undefined&&(head.request.priority==="top"||headNeed<=Math.min(drainedRoom,drainedBudget)||nowMs-queuedSince(head)<policy.wait.agingMilliseconds&&!hostHeadYieldsV1(policy,head,nowMs))?head:undefined;
 for(const [at,waiter] of ordered.entries()){
  const key=waiter.request.exclusiveKey;
  if(occupiedByOther(waiter.request)){
   decisions.push(Object.freeze({id:waiter.request.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason:"occupied"}));continue;
  }
  backfilling=false;
  const request=waiter.request,plan=request.operation==="graph-plan"&&request.minimumMegabytes!==undefined,need=(jobs:number)=>Math.min(request.fixedMegabytes+jobs*request.perJobMegabytes,cap),waited=nowMs-waiter.arrivedAtMs,past=waited>=hostWaitDeadlineMillisecondsV1(policy,request.priority),quiet=request.quiet===true,grows=waiter.grow===true&&waiter.upgrade===true,elastic=request.elastic===true,avoids=quiet&&softLeft>0,ownChild=elastic&&request.holder!==undefined&&active.some(grant=>grant.id===request.holder),pause=avoids?undefined:soft;
  const graphFitsLoad=(request.operation==="graph"||request.operation==="graph-plan")&&request.minimumJobs===1&&(host.load??0)+request.cpuPerJob<=ceiling;
  const booked=waiter.upgrade===true?active.find(grant=>grant.id===request.id):undefined,replaced=booked??(waiter.rebuild!==undefined?ledger.find(grant=>grant.id===request.id):undefined);
  const resumedTree=booked===undefined&&replaced!==undefined?observedTreeKeyV1(replaced):undefined;
  const held=booked!==undefined?residentOf(booked)??0:Math.max(0,(replaced?.observedMegabytes??0)-(resumedTree===undefined?0:managedTrees.get(resumedTree)??0));
  const credit=booked===undefined&&replaced!==undefined?Math.min(held,unmanagedPending):0,remainingShare=Math.max(0,cap-unmanagedPending),creditedShare=Math.max(0,cap-unmanagedPending+credit),budgetCredit=Math.floor(creditedShare*policy.memory.budgetBasisPoints/10000)-Math.floor(remainingShare*policy.memory.budgetBasisPoints/10000);
  const service=hostServiceWaiterV1(waiter),light=request.light===true&&!service,slack=service?Math.max(0,unmanaged-(host.unmanagedMegabytes??0)):0;
  if(hostMeasuredPlanGrowthV1(ledger,waiter)&&need(request.minimumJobs)>hostGrowthReachMegabytesV1(policy,host)){decisions.push(Object.freeze({id:request.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason:"growth-exceeds-host" as const}));continue;}
  const owner=isGrowth(waiter)?active.find(grant=>grant.id===hostGrowthParentV1(request.label)):undefined,freeObserved=roomObserved+(booked?unrealizedOf(booked):0)+(owner?unrealizedOf(owner):0)+(request.install===true?reclaimObserved:0),freeBudget=roomBudget+(booked?committedOf(booked):budgetCredit)+slack+(request.install===true?reclaimBudget:0),freeLoad=request.install===true?Infinity:loadRoom===Infinity||!booked?loadRoom:loadRoom+Math.max(host.load??0,ledgerCpu)-Math.max(host.load??0,ledgerCpu-booked.cpu),freeRampers=rampers-(booked?.rampSlot===true&&ramping(booked)?1:0);
  const costObserved=(jobs:number)=>Math.max(0,need(jobs)-held),costBudget=(jobs:number)=>Math.max(need(jobs),held),fits=(jobs:number)=>costObserved(jobs)<=freeObserved&&(isGrowth(waiter)||costBudget(jobs)<=freeBudget)||booked!==undefined&&costObserved(jobs)<=unrealizedOf(booked)&&costBudget(jobs)<=committedOf(booked)||hostRebuildKeepsReservationV1(waiter,booked,jobs,need(jobs));
  const essential=(request.essential===true&&elastic||request.prerequisite===true)&&replaced===undefined&&!active.some(grant=>grant.label===request.label&&grant.holder===request.holder&&grant.session===waiter.session&&grant.id!==request.id);
  const heavy=hostHeavyWaiterV1(policy,cap,waiter,Math.min(drainedRoom,drainedBudget)),whole=request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes;
  const heavyBlocked=heavy&&(heavyTaken||active.some(grant=>grant.id!==request.id&&grant.heavy===true));
  const refuse=(reason:HostReasonV1,essentialOverride=true):void=>{if(essentialOverride&&essential&&hard===undefined){admit(request.minimumJobs,"override",need(request.minimumJobs));return;}const rule=hostClassRuleV1(request.priority);if(rule.holdsBack.length>0){const least=heavy?whole:minimumOf(waiter)??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes;if(least<=Math.floor(cap*policy.memory.budgetBasisPoints/10000)&&(least<=Math.min(drainedRoom,drainedBudget)||!hostHeadYieldsV1(policy,waiter,nowMs)))for(const held of rule.holdsBack)heldNeeds.set(held,Math.max(heldNeeds.get(held)??0,!heldNeeds.has(held)||waiter===line?Math.min(least,cap):0));}if(!grows&&!elastic&&rule.raisesBarrier)waits=true;decisions.push(Object.freeze({id:request.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason}));};
  const admit=(jobs:number,reason:HostReasonV1,megabytes?:number):void=>{const reserved=megabytes??need(jobs);if(heavyBlocked){refuse("queue-order",false);return;}if(heavy&&(jobs<request.preferredJobs||reserved<whole)){refuse("memory",false);return;}if(key!==undefined)occupied.set(key,request.id);if(request.priority==="lent")lentTaken+=reserved;if(heavy)heavyTaken=true;if(barrier!==undefined)barrier={...barrier,extra:barrier.extra-reserved};roomObserved=freeObserved-(request.install===true?unrealized:0)-Math.max(0,reserved-held);roomBudget=freeBudget-slack-(request.install===true?reclaimBudget:0)-Math.max(reserved,held);unmanagedPending-=credit;if(resumedTree!==undefined)managedTrees.set(resumedTree,Math.max(replaced?.observedMegabytes??0,managedTrees.get(resumedTree)??0));if(loadRoom!==Infinity)loadRoom=(request.install===true?loadRoom:freeLoad)-jobs*request.cpuPerJob;own+=jobs*request.cpuPerJob-(booked?.cpu??0);admitted++;if(easyOn&&request.expectedMilliseconds!==undefined)pendingReleases.push({endsAtMs:hostBackfillStretchedEndV1(policy,nowMs,request.expectedMilliseconds),megabytes:reserved});if(waiter.session!==undefined)sessions.add(waiter.session);rampers=freeRampers+(request.rampSlot===true?1:0);if(quiet){quietLeft--;softLeft--;}else if(!backfilling)for(const head of heads){head.bypasses++;if(head.bypasses>=policy.wait.maximumBypasses)blocked=true;}const rule:HostAdmissionV1["rule"]=reason==="override"?"essential":grows?"grow":request.priority==="lent"?(backfilling?"lent-backfill":"lent"):backfilling?"backfill":waiter.rebuild!==undefined?"rebuild":"room";decisions.push(Object.freeze({id:request.id,verdict:"admit",jobs,reservedMegabytes:reserved,reason,trace:Object.freeze({rule,spareMegabytes:Math.floor(Math.min(roomObserved,roomBudget)),ahead:at})}));};
  if(slotsLimited(waiter)){refuse("run-slots");continue;}
  if(sessionLimited(waiter)){refuse("session-cap");continue;}
  if(plan&&waiter.grow!==true&&waiter.upgrade!==true&&!isGrowth(waiter)&&active.some(grant=>grant.operation==="graph-plan"&&grant.pid===waiter.pid&&grant.id!==request.id&&(grant.observedMegabytes??0)*10000>=grant.reservedMegabytes*GRAPH_PLAN_GROWING_BASIS_POINTS_V1)){refuse("queue-order");continue;}
  const relaxed=relaxedOf(waiter),minimum=minimumOf(waiter);
  const leastMegabytes=heavy?whole:minimum??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,limitMegabytes=Math.floor(Math.max(0,cap-hostInteractiveReserveMegabytesV1(policy,host))*policy.memory.budgetBasisPoints/10000),infeasible=leastMegabytes>limitMegabytes;
  if(waiter.rebuild!==undefined&&leastMegabytes>limitMegabytes){refuse("never");continue;}
  if(hard){
   refuse(waiter.rebuild===undefined&&replaced===undefined&&!elastic&&!quiet&&infeasible&&waited>=hostStarvedMillisecondsV1(policy)?"starved":hard);
   continue;
  }
  if(!isGrowth(waiter)&&heldNeeds.has(request.priority)&&need(request.minimumJobs)>Math.min(drainedRoom,drainedBudget)-heldNeeds.get(request.priority)!-lentHeld-lentTaken){refuse("queue-order");continue;}
  if(heavyBlocked){refuse("queue-order",false);continue;}
  const lineOpen=line!==undefined&&!decisions.some(row=>row.id===line.request.id&&row.verdict==="admit")?line:undefined;
  const topQuietAhead=quiet&&quietLeft>0&&request.priority==="top"&&lineOpen!==undefined&&lineOpen.request.priority!=="top";
  const lineEasy=backfillOn&&!topQuietAhead&&lineOpen!==undefined&&lineOpen.request.priority!=="top"&&waiter!==lineOpen&&booked===undefined&&!elastic&&request.priority!=="lent"?easyOf({need:headNeed,waited:nowMs-queuedSince(lineOpen)},request,need(request.minimumJobs),Math.min(freeObserved,freeBudget)):undefined;
  let easyCap=lineEasy?.cap??Infinity;
  if(lineOpen!==undefined&&!occupiedByOther(lineOpen.request)&&waiter!==lineOpen&&!isGrowth(waiter)&&lineEasy===undefined&&!topQuietAhead&&(queuedSince(waiter)>queuedSince(lineOpen)||lineOpen.request.priority==="top")&&request.priority!=="lent"&&!service&&!light&&hostClassRuleV1(request.priority).outranksLine!==true&&!(policy.wait.interactiveAhead===true&&request.priority==="interactive"&&!promoted.has(request.id)&&lineOpen.request.priority==="batch")&&!(plan&&lineOpen.request.operation!=="graph-plan")&&booked===undefined&&!(lineOpen.request.priority!=="top"&&costObserved(request.minimumJobs)+headNeed<=freeObserved&&costBudget(request.minimumJobs)+headNeed<=freeBudget)&&!(lineOpen.request.priority!=="top"&&nowMs-queuedSince(lineOpen)>=hostWaitDeadlineMillisecondsV1(policy,lineOpen.request.priority)&&policy.wait.farHeadBasisPoints!==undefined&&Math.min(observed,budget)*10000<headNeed*policy.wait.farHeadBasisPoints&&nowMs-queuedSince(lineOpen)<hostStarvedMillisecondsV1(policy)&&ledger.filter(grant=>grant.id!==lineOpen.request.id&&grant.admittedAtMs>=lineOpen.arrivedAtMs&&grant.quiet!==true).length+decisions.filter(row=>row.verdict==="admit").length<policy.wait.maximumBypasses)&&!(lineOpen.request.priority!=="top"&&nowMs-queuedSince(lineOpen)>=reserveEndOf(headNeed)&&!decisions.some(row=>row.id===lineOpen.request.id&&row.verdict==="admit")&&need(request.minimumJobs)<=Math.min(drainedRoom,drainedBudget)-headNeed-ledger.reduce((sum,grant)=>sum+(grant.id!==lineOpen.request.id&&grant.admittedAtMs>=lineOpen.arrivedAtMs?committedOf(grant):0),0)-decisions.reduce((sum,row)=>sum+(row.verdict==="admit"?row.reservedMegabytes:0),0))){refuse("queue-order");continue;}
  if(grows){
   if(blocked||waits){refuse("queue-order");continue;}
   if(replaced===undefined||replaced.grownAtMs!==undefined&&ramping(replaced)){refuse("ramp");continue;}
   if(soft!==undefined){refuse(soft);continue;}
   const roomy=(jobs:number)=>{const wanted=Math.min(request.fixedMegabytes+(jobs+protocol.growSpareJobs)*request.perJobMegabytes,cap);return Math.max(0,wanted-held)<=freeObserved&&Math.max(wanted,held)<=freeBudget;};
   let jobs=0;for(let candidate=request.preferredJobs;candidate>=request.minimumJobs;candidate--)if(roomy(candidate)&&candidate*request.cpuPerJob<=freeLoad){jobs=candidate;break;}
   if(jobs>0)admit(jobs,jobs<request.preferredJobs?"reduced":"fits",Math.max(replaced.reservedMegabytes,need(jobs)));else refuse(roomy(request.minimumJobs)?"load":"memory");
   continue;
  }
  const barred=!isGrowth(waiter)&&!(plan&&!planBarrier)&&(blocked&&!(quiet&&quietLeft>0)||reserved&&!quiet&&(active.length-(booked?1:0)>0||admitted>0));
  const fundedRebuild=barred&&waiter.rebuild!==undefined&&booked?.retainReservation===true
   && request.preferredJobs===booked.jobs&&request.preferredJobs*request.cpuPerJob===booked.cpu
   && need(request.preferredJobs)===booked.reservedMegabytes&&leastMegabytes<=booked.reservedMegabytes
   && (costObserved(request.preferredJobs)<=unrealizedOf(booked)&&costBudget(request.preferredJobs)<=committedOf(booked)||hostRebuildKeepsReservationV1(waiter,booked,request.preferredJobs,need(request.preferredJobs)));
  const ahead=(service||light)&&!quiet&&!elastic&&(booked===undefined||service&&waiter.rebuild!==undefined)||policy.wait.interactiveAhead===true&&barrier!==undefined&&!barrier.interactive&&!barrier.aged&&booked===undefined&&!quiet&&!elastic&&request.priority==="interactive"&&!promoted.has(request.id);
  const barrierEasy=backfillOn&&barred&&barrier!==undefined&&barrier.head!=="strict"&&booked===undefined&&!elastic&&request.priority!=="lent"?easyOf(barrier.head,request,need(request.minimumJobs),Math.min(freeObserved,freeBudget)):undefined;
  if(elastic&&(blocked||waits)||barred&&!fundedRebuild&&!ahead&&barrierEasy===undefined&&!(barrier!==undefined&&barrier.soft&&booked===undefined&&!quiet&&!elastic&&request.priority!=="lent"&&need(request.minimumJobs)<=barrier.extra)){refuse("queue-order");continue;}
  backfilling=barred&&!fundedRebuild;
  if(barrierEasy!==undefined)easyCap=Math.min(easyCap,barrierEasy.cap);
  if(quiet&&planGrowthWaits&&replaced===undefined&&waiter.upgrade!==true&&waiter.grow!==true){refuse("queue-order");continue;}
  if(quiet&&quietLeft<=0){refuse("quiet-limit");continue;}
  if(request.rampSlot===true&&freeRampers>=rampSlots){refuse("ramp");continue;}
  if(minimum!==undefined&&infeasible&&replaced===undefined&&!elastic&&!quiet){refuse("never");continue;}
  if(waiter.rebuild!==undefined&&minimum!==undefined&&replaced!==undefined&&!fits(request.minimumJobs)&&(pause===undefined||past)){
   const booking=Math.max(replaced.reservedMegabytes,Math.min(need(request.minimumJobs),held+freeObserved,freeBudget));
   if(booking>=minimum){admit(request.minimumJobs,"shrunk",booking);continue;}
  }
  if(waiter.upgrade===true&&waiter.rebuild===undefined&&replaced!==undefined&&booked!==undefined&&minimum!==undefined&&!fits(request.minimumJobs)&&pause===undefined){
   const booking=Math.min(need(request.minimumJobs),held+freeObserved,freeBudget);
   if(booking>=minimum&&booking>replaced.reservedMegabytes){admit(request.minimumJobs,"shrunk",booking);continue;}
  }
  const allotted=(jobs:number):boolean=>minimum===undefined||need(jobs)>=minimum,memoryFits=fits(request.minimumJobs)&&allotted(request.minimumJobs),shrinkable=minimum!==undefined&&replaced===undefined&&!elastic&&!quiet&&minimum<need(request.minimumJobs),lendable=planLoans&&plan&&waited>=policy.wait.bypassMilliseconds&&soft===undefined?active.reduce((sum,grant)=>sum+(grant.id!==request.id&&!retainsHostReservationV1(grant)&&ramping(grant)?unrealizedOf(grant):0),0):0,ownLent=planLoans&&plan?active.reduce((sum,grant)=>sum+(grant.id!==request.id&&grant.operation==="graph-plan"&&grant.pid===waiter.pid&&grant.quiet!==true?unrealizedOf(grant):0),0):0,room=Math.min(freeObserved,freeBudget)+lendable+ownLent,shrunk=shrinkable&&!memoryFits&&room>=minimum!?Math.min(need(request.minimumJobs),room):0,first=!elastic&&waiter.session!==undefined&&own<ceiling+host.cores&&!sessions.has(waiter.session)&&active.every(grant=>grant.id===request.id||grant.session!==waiter.session);
  let jobs=0;
  if(pause===undefined)for(let candidate=request.preferredJobs;candidate>=request.minimumJobs;candidate--)if(fits(candidate)&&allotted(candidate)&&need(candidate)<=easyCap&&(avoids||ownChild||candidate*request.cpuPerJob<=freeLoad)){jobs=candidate;break;}
  if(jobs===0&&(pause===undefined||relaxed&&shrunk>0||shrunk>0&&(past||active.length-(booked?1:0)===0&&admitted===0))&&(memoryFits||shrunk>0)&&(avoids||graphFitsLoad||first&&replaced===undefined||own-(booked?.cpu??0)+request.minimumJobs*request.cpuPerJob<=ceiling))jobs=request.minimumJobs;
  if(jobs>0){if(shrunk>0&&jobs===request.minimumJobs)admit(jobs,"shrunk",shrunk);else admit(jobs,lineEasy?.horizon===true||barrierEasy?.horizon===true?"backfilled":jobs<request.preferredJobs?"reduced":"fits");continue;}
  if(shrunk>0&&!active.some(grant=>grant.id!==request.id&&hostWorkingGrantV1(grant))&&admitted===0&&waited>=policy.load.overrideAfterMilliseconds){admit(request.minimumJobs,"shrunk",shrunk);continue;}
  if(infeasible&&!memoryFits&&shrunk===0&&waiter.rebuild===undefined&&replaced===undefined&&!elastic&&!quiet&&waited>=hostStarvedMillisecondsV1(policy)){refuse("starved");continue;}
  if(waiter.rebuild===undefined&&pause===undefined&&memoryFits&&replaced!==undefined){const cores=Math.min(request.preferredJobs,Math.floor((ceiling-own+(booked?.cpu??0)-ordered.slice(at+1).filter(later=>later.upgrade!==true&&later.grow!==true&&later.request.elastic!==true).reduce((sum,later)=>sum+later.request.minimumJobs*later.request.cpuPerJob,0))/request.cpuPerJob));if(cores>=1||first){admit(Math.max(1,cores),"reduced",need(request.minimumJobs));continue;}}
  const reason:HostReasonV1=!memoryFits?"memory":pause??"load";
  if(waiter.rebuild===undefined&&reason==="memory"&&replaced!==undefined&&active.every(grant=>grant.id===request.id||grant.quiet===true&&growing.has(grant.id))&&admitted===0&&!quiet){const fitted=Math.min(need(request.minimumJobs),held+freeObserved,freeBudget),units=request.perJobMegabytes>0?Math.max(1,Math.min(request.preferredJobs,Math.floor((fitted-request.fixedMegabytes)/request.perJobMegabytes))):request.preferredJobs;admit(units,"override",Math.max(replaced.reservedMegabytes,Math.min(fitted,need(units))));}
  else if((reason!=="memory"||pause===undefined&&!quiet&&request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes<=Math.min(host.availableMegabytes,drainedRoom+Math.floor(floor/2),drainedBudget))&&!elastic&&!active.some(grant=>grant.id!==request.id&&hostWorkingGrantV1(grant))&&admitted===0&&waited>=policy.load.overrideAfterMilliseconds)admit(request.minimumJobs,"override");
  else{
   refuse(reason);
   if((reason==="memory"||reason==="load")&&!quiet&&!elastic&&hostClassRuleV1(request.priority).raisesBarrier){
    const reservable=soft===undefined&&!infeasible&&request.minimumJobs*request.cpuPerJob<=ceiling,drains=reservable&&need(request.minimumJobs)<=Math.min(drainedRoom,drainedBudget),bypasses=ledger.filter(grant=>grant.id!==request.id&&grant.quiet!==true&&grant.admittedAtMs>=waiter.arrivedAtMs).length;
    if(drains&&hostMeasuredPlanGrowthV1(ledger,waiter))planGrowthWaits=true;
    const hold=():void=>{const newer=ledger.filter(grant=>grant.id!==request.id&&grant.admittedAtMs>=waiter.arrivedAtMs),laterCredits=observedTreeCreditsV1(newer,reservationOf),laterCommitted=newer.reduce((sum,grant)=>sum+committedHostMegabytesV1(policy,grant,nowMs,reservationOf(grant),laterCredits.get(grant)??grant.observedMegabytes),0);const extra=drains?Math.min(drainedRoom,drainedBudget)-Math.min(minimumOf(waiter)??Infinity,need(request.minimumJobs))-laterCommitted-decisions.reduce((sum,row)=>sum+(row.verdict==="admit"?row.reservedMegabytes:0),0):Infinity,soft=waited>=policy.wait.bypassMilliseconds&&(waited<backfillBound||waited>=reserveEndOf(Math.max(need(request.minimumJobs),headNeed)));const asked=request.priority==="interactive"&&!promoted.has(request.id);const old=promoted.has(request.id);const head=request.priority==="top"?"strict" as const:{need:Math.min(minimumOf(waiter)??Infinity,need(request.minimumJobs)),waited};barrier=barrier===undefined?{extra,soft,interactive:asked,aged:old,head}:{extra:Math.min(barrier.extra,extra),soft:barrier.soft&&soft,interactive:barrier.interactive||asked,aged:barrier.aged||old,head:barrier.head};};
    if(reservable&&(waited>=policy.wait.bypassMilliseconds||bypasses>=policy.wait.maximumBypasses)){planBarrier=planBarrier||request.operation==="graph-plan";hold();if(drains){if(waited<policy.wait.agingMilliseconds)blocked=true;}else if(waited<policy.wait.agingMilliseconds&&!hostHeadYieldsV1(policy,waiter,nowMs))reserved=true;}else if(drains){hold();if(waited<policy.wait.agingMilliseconds)heads.push({bypasses});}
   }
  }
 }
 if(active.length===0&&(host.wardenHeldSubjects??0)<=0&&sampled.availableMegabytes>host.availableMegabytes&&!decisions.some(row=>row.verdict==="admit")){
  const room=sampled.availableMegabytes-floor,needOf=(row:HostWaiterV1)=>row.request.fixedMegabytes+row.request.minimumJobs*row.request.perJobMegabytes;
  const stuck=[...waiters].filter(row=>needOf(row)<=room&&decisions.some(decision=>decision.id===row.request.id&&decision.verdict==="wait"&&decision.reason==="memory")).sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs)[0];
  if(stuck!==undefined){
   const megabytes=needOf(stuck),at=decisions.findIndex(row=>row.id===stuck.request.id);
   decisions[at]=Object.freeze({id:stuck.request.id,verdict:"admit",jobs:stuck.request.minimumJobs,reservedMegabytes:megabytes,reason:"fits" as const,trace:Object.freeze({rule:"room" as const,spareMegabytes:room-megabytes,ahead:0})});
  }
 }
 const pressureCharge=sampled.availableMegabytes-host.availableMegabytes;
 return Object.freeze({floorMegabytes:floor,unrealizedMegabytes:unrealized,headroomMegabytes:headroom,...host.unmanagedMegabytes===undefined?{}:{unmanagedMegabytes:unmanaged},...pressureCharge>0?{chargedMegabytes:pressureCharge}:{},binding,loadRoom:reportedLoadRoom,reachableMegabytes:Math.min(drainedRoom,drainedBudget),decisions:Object.freeze(decisions)});
}

/** 🪂️ How long a request that holds the line (it waited `wait.bypassMilliseconds`, the barrier of `decideHostCapacityV1`) may be backfilled before it reserves for good: twice the median wait the live grants measured between arrival and admission (a host whose requests wait for minutes does not freeze its small requests after thirty seconds), at least `wait.bypassMilliseconds` (the measured waits of fewer than three grants say nothing: exactly that) and at most `wait.agingMilliseconds` (from then on the request heads the line and drains the rest, see the starvation ticket). While it is backfillable a smaller request that fits the room right now runs ahead of it when its reservation fits beside what the holder needs once everything running has ended (and the grants admitted since the holder arrived stay counted), so a backfilled request can never delay the holder beyond the end of the grants that already ran when it arrived.
 * @see decideHostCapacityV1
 * @see ../🧪️tests/🪂️backfill/🟦️.ts */
export function hostBackfillBoundMillisecondsV1(policy:HostCapacityPolicyV1,ledger:readonly Pick<HostGrantV1,"admittedAtMs"|"arrivedAtMs">[]):number{
 const waits=ledger.flatMap(grant=>grant.arrivedAtMs!==undefined&&grant.admittedAtMs>=grant.arrivedAtMs?[grant.admittedAtMs-grant.arrivedAtMs]:[]).sort((left,right)=>left-right);
 if(waits.length<3)return policy.wait.bypassMilliseconds;
 return Math.min(policy.wait.agingMilliseconds,Math.max(policy.wait.bypassMilliseconds,2*waits[Math.floor(waits.length/2)]!));
}

/** 🔭️ One estimated release of memory: the grant (or the request admitted in the same round) ends at `endsAtMs` and gives `megabytes` back. */
export type HostBackfillReleaseV1=Readonly<{endsAtMs:number;megabytes:number}>;

/** 🌒️ The earliest feasible start of a head of the line (EASY backfilling): `atMs` is the first estimated end after which the head fits (the room now plus the releases that end by then) and `extraMegabytes` what is left of that room beside the head. `undefined` when the head fits now (it waits for something else) or no estimated release can ever make it fit: a head without a shadow keeps the strict reservation. Releases that are past due count as never ending.
 * @see hostBackfillVerdictV1
 * @see ../🧪️tests/🪂️easy-backfill/🐍️.py */
export type HostShadowV1=Readonly<{atMs:number;extraMegabytes:number}>;
export function hostBackfillShadowV1(nowMs:number,roomMegabytes:number,headMegabytes:number,releases:readonly HostBackfillReleaseV1[]):HostShadowV1|undefined{
 if(roomMegabytes>=headMegabytes)return undefined;
 const ends=releases.filter(row=>row.endsAtMs>nowMs&&row.megabytes>0).sort((left,right)=>left.endsAtMs-right.endsAtMs);
 let room=roomMegabytes;
 for(const [at,row] of ends.entries()){
  room+=row.megabytes;
  if(room>=headMegabytes&&(ends[at+1]===undefined||ends[at+1]!.endsAtMs>row.endsAtMs))return Object.freeze({atMs:row.endsAtMs,extraMegabytes:room-headMegabytes});
 }
 return undefined;
}

/** ⏱️ The estimated end of a run started at `startMs` that is expected to take `expectedMilliseconds`, stretched by `wait.backfillMarginBasisPoints`. */
export function hostBackfillStretchedEndV1(policy:HostCapacityPolicyV1,startMs:number,expectedMilliseconds:number):number{
 return startMs+Math.ceil(expectedMilliseconds*(10000+(policy.wait.backfillMarginBasisPoints??0))/10000);
}

/** ⏲️ When a live grant is expected to release its memory, `undefined` for a grant that carries no estimate. */
export function hostBackfillGrantEndMillisecondsV1(policy:HostCapacityPolicyV1,grant:Pick<HostGrantV1,"admittedAtMs"|"resumedAtMs"|"expectedMilliseconds">):number|undefined{
 return grant.expectedMilliseconds===undefined?undefined:hostBackfillStretchedEndV1(policy,grant.resumedAtMs??grant.admittedAtMs,grant.expectedMilliseconds);
}

/** 🪂️ Whether a later request may run ahead of a head of the line without delaying its shadow: `time` when it is expected to end (stretched by the margin) no later than the shadow and the head has not aged (`wait.agingMilliseconds`: past it only the room counts, so a wrong estimate cannot starve an aged head), else `room` when what it needs fits beside the head at the shadow; `cap` is the most it may reserve (unbounded for `time`). `undefined`: it waits behind the head.
 * @see ../🧪️tests/🪂️easy-backfill/🟦️.ts */
export function hostBackfillVerdictV1(policy:HostCapacityPolicyV1,shadow:HostShadowV1,facts:Readonly<{nowMs:number;needMegabytes:number;expectedMilliseconds?:number;headWaitedMilliseconds:number}>):Readonly<{cap:number;by:"time"|"room"}>|undefined{
 if(facts.expectedMilliseconds!==undefined&&facts.headWaitedMilliseconds<policy.wait.agingMilliseconds&&hostBackfillStretchedEndV1(policy,facts.nowMs,facts.expectedMilliseconds)<=shadow.atMs)return Object.freeze({cap:Infinity,by:"time" as const});
 return facts.needMegabytes<=shadow.extraMegabytes?Object.freeze({cap:shadow.extraMegabytes,by:"room" as const}):undefined;
}

/** 🪂️ Whether a request that fits the room now may run ahead of a head of the line although no shadow vouches for it (the grants that hold the memory carry no estimate, or only past-due ones, so the head has no feasible start to protect): when it is expected to end within `wait.backfillAllowanceMilliseconds` (its learned duration, else `wait.backfillAssumedMilliseconds`, stretched by the margin) and the head has waited less than `wait.backfillFreezeMilliseconds` (default `wait.agingMilliseconds`). The head is delayed by at most the freeze plus one allowance; from the freeze on the memory drains toward it. Needs the margin: without EASY backfilling nothing runs ahead.
 * @see ../🧪️tests/🪂️allowance-backfill/🐍️.py
 * @see hostBackfillVerdictV1 */
export function hostBackfillAllowanceV1(policy:HostCapacityPolicyV1,facts:Readonly<{expectedMilliseconds?:number;headWaitedMilliseconds:number}>):boolean{
 const allowance=policy.wait.backfillAllowanceMilliseconds;
 if(allowance===undefined||policy.wait.backfillMarginBasisPoints===undefined)return false;
 const expected=facts.expectedMilliseconds??policy.wait.backfillAssumedMilliseconds;
 return expected!==undefined&&facts.headWaitedMilliseconds<(policy.wait.backfillFreezeMilliseconds??policy.wait.agingMilliseconds)&&hostBackfillStretchedEndV1(policy,0,expected)<=allowance;
}

/** 🪑️ When the exclusive reservation of a head of the line ends: a head that waited `wait.starvedMilliseconds` (the longest a request that cannot be served waits before it is refused as starved) has reserved the room that long without the grants that ran when it arrived ending, so keeping every smaller request out helps nobody. From then on a request that fits runs ahead of it only while it fits beside what the head needs once every grant that ran when the head arrived has ended (the grants admitted since the head arrived stay counted, the same room as the soft barrier): a near head is never delayed beyond the end of those grants, whatever runs ahead; a far head that waited past its batch deadline may in addition be passed by requests that fit the room now, at most `wait.maximumBypasses` of them running or admitted at a time, and only until it waited `wait.starvedMilliseconds`: the ledger forgets a grant that ended, so the count alone lets a stream of short requests pass such a head for ever; and the host does not idle behind a head that only a long-running grant can free. A far head (the room that is free for it right now is below `wait.farHeadBasisPoints` of what it needs) cannot start before older grants end however strictly it reserves, so its reservation ends after `wait.farHeadMilliseconds` already (EASY backfilling with a bounded aging cap): requests that fit beside it once everything running has ended run ahead of it, a head that is near keeps the next free room until `starvedMilliseconds`. Never (`Infinity`) for a policy without `starvedMilliseconds`.
 * @see decideHostCapacityV1
 * @see ../🧪️tests/🪑️head-yield/🟦️.ts
 * @see ../🧪️tests/🚧️head-of-line/🟦️.ts */
export function hostReservationEndMillisecondsV1(policy:HostCapacityPolicyV1,farHead=false):number{
 return farHead?Math.min(hostStarvedMillisecondsV1(policy),policy.wait.farHeadMilliseconds??Infinity):hostStarvedMillisecondsV1(policy);
}

/** 🚫️ Whether a request can never run on this machine, whatever else runs: its declared hard floor (`minimumMegabytes`; a request without one is reshaped to the host, never refused for its size) exceeds the memory the host may give out at all (the memory above its floor, within the authored budget share). Quiet, elastic and held (replacing) requests are judged by the grant they grow from, never here. A pure function the gate applies the moment a request arrives, so no request waits for what no release can ever give.
 * @see decideHostCapacityV1 */
export function hostRequestNeverFitsV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">,request:HostRequestV1):boolean{
 const limit=Math.floor(Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host))*policy.memory.budgetBasisPoints/10000);
 return request.quiet!==true&&request.elastic!==true&&request.minimumMegabytes!==undefined&&request.minimumMegabytes>limit;
}

/** 🪢️ Whether a request waits for itself: the grants of its own ancestors (the enclosing commands that wait for it, so never release before it ends) count as held for ever, hence the most any wait can give it is the budget of the machine less what they hold. It is deadlocked only when its least need exceeds that; memory that foreign processes hold is no deadlock ({@link hostAncestorOverrideV1} admits the request once only its ancestors run). A pure function the gate applies to every waiting request that has ancestors, so a nested request never queues behind the grant of the command it runs in.
 * @see ../🧪️tests/🪢️ancestors/🟦️.ts */
export function hostAncestorDeadlockV1(policy:HostCapacityPolicyV1,facts:Readonly<{totalMegabytes:number;floorMegabytes:number;minimumMegabytes:number;ancestors:number;ancestorMegabytes:number}>):Readonly<{deadlocked:boolean;possibleMegabytes:number}>{
 const possible=Math.max(0,Math.floor(Math.max(0,facts.totalMegabytes-facts.floorMegabytes)*policy.memory.budgetBasisPoints/10000)-facts.ancestorMegabytes);
 return Object.freeze({deadlocked:facts.ancestors>0&&(facts.minimumMegabytes>possible),possibleMegabytes:possible});
}

/** 🪃️ Whether a request that waits for memory is admitted at its minimum by override because nothing runs but its kin: the grants of the enclosing commands that wait for it and the grants of its own process (a service that waits for its own plan runs beside its standing grant), none of which can release before it ends. After `load.overrideAfterMilliseconds` of waiting, with no soft stop and room in the memory the host can still give out (`headroomMegabytes`, the available memory plus its swap room) for its least need (`needMegabytes`: the minimum it can run at, never the memory it would like), exactly as the override of the decision treats a request that waits alone. A running grant of any other process (`foreignRunning`) keeps the ordinary queue. Quiet and elastic requests keep their own rules. A pure function the gate applies to every waiting request that has kin; the idle host so never starves the head of the queue.
 * @see hostAncestorDeadlockV1
 * @see ../🧪️tests/🪢️ancestors/🟦️.ts */
export function hostAncestorOverrideV1(policy:HostCapacityPolicyV1,facts:Readonly<{kin:number;foreignRunning:number;waitedMilliseconds:number;needMegabytes:number;headroomMegabytes:number;soft:boolean;quiet:boolean;elastic:boolean}>):boolean{
 return facts.kin>0&&facts.foreignRunning===0&&!facts.soft&&!facts.quiet&&!facts.elastic&&facts.waitedMilliseconds>=policy.load.overrideAfterMilliseconds&&facts.needMegabytes<=facts.headroomMegabytes;
}

/** 🪆️ What a request that waits at the machine draws from the grant of an ancestor process instead: the ancestor with the most free memory in its grant (its reservation times `wait.nestedLeaseBasisPoints`, less the leases that rows with `nestedIn` of it already draw) lends the request the memory of its jobs, as many as fit up to the preferred count, when that covers the least the request needs. `undefined` when the policy lends nothing, no ancestor holds a live grant or the free part is too small, so the request keeps waiting at the machine. A pure function.
 * @see ../🧪️tests/🪆️nested-lease/🟦️.ts */
export function hostNestedLeaseV1(policy:HostCapacityPolicyV1,facts:Readonly<{request:Pick<HostRequestV1,"fixedMegabytes"|"perJobMegabytes"|"minimumJobs"|"preferredJobs"|"minimumMegabytes">;ancestors:readonly Pick<HostGrantV1,"id"|"reservedMegabytes"|"lentSinceMs"|"nestedIn">[];ledger:readonly Pick<HostGrantV1,"reservedMegabytes"|"nestedIn">[]}>):Readonly<{ancestor:string;jobs:number;megabytes:number;granted:number}>|undefined{
 const share=policy.wait.nestedLeaseBasisPoints;
 if(share===undefined)return undefined;
 const {request}=facts,least=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,wanted=request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes;
 const rooms=facts.ancestors.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined).map(row=>Object.freeze({id:row.id,granted:row.reservedMegabytes,free:Math.floor(row.reservedMegabytes*share/10000)-facts.ledger.reduce((sum,lease)=>sum+(lease.nestedIn===row.id?lease.reservedMegabytes:0),0)})).sort((left,right)=>right.free-left.free||(left.id<right.id?-1:1));
 const room=rooms[0];
 if(room===undefined||room.free<least)return undefined;
 const jobs=request.perJobMegabytes>0?Math.min(request.preferredJobs,Math.max(request.minimumJobs,Math.floor((room.free-request.fixedMegabytes)/request.perJobMegabytes))):request.preferredJobs;
 const megabytes=Math.min(room.free,Math.max(least,Math.min(wanted,request.fixedMegabytes+jobs*request.perJobMegabytes)));
 return Object.freeze({ancestor:room.id,jobs,megabytes,granted:room.granted});
}

/** 🧾️ What a request still needs from the machine when an ancestor process already holds `creditMegabytes` for it: the credit lowers the fixed memory first, then the memory of each of the least jobs, and the declared minimum by the whole credit, never below zero, so a request must never wait for memory its own ancestor holds.
 * @see ../🧪️tests/🪆️nested-lease/🟦️.ts */
export function creditHostRequestV1<T extends Pick<HostRequestV1,"fixedMegabytes"|"perJobMegabytes"|"minimumJobs"|"minimumMegabytes">>(request:T,creditMegabytes:number):T{
 if(!(creditMegabytes>0))return request;
 const fixed=Math.max(0,request.fixedMegabytes-creditMegabytes),rest=Math.max(0,creditMegabytes-request.fixedMegabytes),jobs=Math.max(1,request.minimumJobs);
 return Object.freeze({...request,fixedMegabytes:fixed,perJobMegabytes:Math.max(0,request.perJobMegabytes-Math.ceil(rest/jobs)),...request.minimumMegabytes===undefined?{}:{minimumMegabytes:Math.max(0,request.minimumMegabytes-creditMegabytes)}});
}

/** 🔁️ The deadlock of admissions that wait for each other: every running grant of the machine (one that is neither lent nor itself leased from an ancestor) has a waiting admission in its process tree (`ancestry` of a waiter lists its own pid and those of its ancestors), so nobody who holds memory can finish and give it back, and every such waiter has waited at least `limitMilliseconds`. The youngest of them (latest arrival, then the larger id) is the victim: it is refused with the retryable exit so its holder fails, releases and lets the rest go on. `none` while some holder works, while a waiter has not reached the limit yet or when nothing runs. A pure function of the facts.
 * @see ../🧪️tests/🪆️nested-lease/🟦️.ts */
export type HostWaitDeadlockV1=Readonly<{kind:"none"}>|Readonly<{kind:"refuse";victim:string;holders:readonly string[];waiters:readonly string[];waitedMilliseconds:number}>;
export function resolveHostWaitDeadlockV1(facts:Readonly<{nowMs:number;limitMilliseconds:number;ledger:readonly Pick<HostGrantV1,"id"|"pid"|"label"|"operation"|"lentSinceMs"|"nestedIn">[];waiters:readonly Readonly<{id:string;arrivedAtMs:number;ancestry:readonly number[]}>[]}>):HostWaitDeadlockV1{
 const none:HostWaitDeadlockV1=Object.freeze({kind:"none"}),holders=facts.ledger.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined);
 if(holders.length===0||!Number.isFinite(facts.limitMilliseconds))return none;
 const stuck=new Map<string,Readonly<{id:string;arrivedAtMs:number}>>();
 for(const holder of holders){
  const under=facts.waiters.filter(waiter=>holder.pid>0&&waiter.ancestry.includes(holder.pid));
  if(under.length===0)return none;
  for(const waiter of under)stuck.set(waiter.id,waiter);
 }
 const rows=[...stuck.values()];
 if(rows.some(row=>facts.nowMs-row.arrivedAtMs<facts.limitMilliseconds))return none;
 const victim=rows.reduce((young,row)=>row.arrivedAtMs>young.arrivedAtMs||row.arrivedAtMs===young.arrivedAtMs&&row.id>young.id?row:young);
 return Object.freeze({kind:"refuse",victim:victim.id,holders:Object.freeze(holders.map(row=>row.label??row.operation).sort()),waiters:Object.freeze(rows.map(row=>row.id).sort()),waitedMilliseconds:facts.nowMs-victim.arrivedAtMs});
}

/** 🛟️ Whether a request can run below its estimate after waiting for memory that the live grants cannot free. The headroom must still cover both its declared minimum, if any, and the policy minimum. Quiet, elastic and replacing requests and any soft stop keep their own rules.
 * @see evaluateHostCapacityV1 */
export function unsatisfiableHostRequestV1(policy:HostCapacityPolicyV1,facts:Readonly<{waitedMilliseconds:number;roomMegabytes:number;drainedMegabytes:number;needMegabytes:number;minimumMegabytes?:number;admitted:number;replaced:boolean;quiet:boolean;elastic:boolean;pause:unknown}>):boolean{
 const minimum=Math.max(facts.minimumMegabytes??0,policy.estimates.minimumMegabytes);
 return facts.pause===undefined&&!facts.replaced&&!facts.quiet&&!facts.elastic&&facts.admitted===0&&facts.drainedMegabytes<facts.needMegabytes&&facts.waitedMilliseconds>=policy.wait.bypassMilliseconds&&facts.roomMegabytes>=minimum;
}

/** 🪴️ How many consecutive grow attempts of one grant were admitted and the fewest jobs any of them admitted. */
export type HostGrowthSettleV1=Readonly<{attempts:number;jobs:number}>;

/** ⏲️ The time hysteresis of a growth: a grant grows only after `growSettleAttempts` consecutive attempts (one per heartbeat) were admitted, and then to the fewest jobs any of them admitted; one refused attempt starts the count again, so memory that frees up for a moment never grows a run.
 * @see ../🧪️tests/🔼️upgrade/🌱️grow/🐍️oracle/🐍️.py */
export function settleHostGrowthV1(previous:HostGrowthSettleV1|undefined,decision:Pick<HostDecisionV1,"verdict"|"jobs">):Readonly<{next:HostGrowthSettleV1|undefined;jobs:number|undefined}>{
 if(decision.verdict!=="admit")return Object.freeze({next:undefined,jobs:undefined});
 const next=Object.freeze({attempts:(previous?.attempts??0)+1,jobs:Math.min(previous?.jobs??decision.jobs,decision.jobs)});
 return next.attempts>=protocol.growSettleAttempts?Object.freeze({next:undefined,jobs:next.jobs}):Object.freeze({next,jobs:undefined});
}

/** 🎯️ The plan a process carries, followed to the grant row as it is now: fewer jobs after a partial growth, more after a grant admitted with fewer jobs grew, the cores of the grant and the memory the jobs may hold in proportion; the same plan when the row is quiet, belongs to another grant or holds the same jobs. */
export function followHostGrantPlanV1(plan:HostPlanV1,grant:Pick<HostGrantV1,"id"|"jobs"|"cpu"|"quiet">):HostPlanV1{
 if(grant.id!==plan.id||grant.quiet===true||grant.jobs===plan.jobs)return plan;
 return requireHostCapacityV1<HostPlanV1>("Plan",Object.freeze({...plan,jobs:grant.jobs,cpu:grant.cpu,memoryMegabytes:Math.floor(plan.memoryMegabytes*grant.jobs/plan.jobs)}));
}

/** 🚑️ The class a process asks its capacity requests in through its environment (`Protocol.priorityEnvironment`), `undefined` when it names none or an unknown class: the ready supervisor starts its stage commands as `interactive`, so the commands that make a worker ready are served before the batch reservations of the foreground work of the same machine (they still need the memory to fit: nothing is overcommitted, and a batch request that waited `wait.agingMilliseconds` ranks as interactive again).
 * @see ../🧬️schema/🔣️.json
 * @see ../🧪️tests/🚑️priority/🐍️oracle/🐍️.py */
export function hostEnvironmentPriorityV1(environment:Readonly<Record<string,string|undefined>>|undefined):"background"|"batch"|"interactive"|"speculative"|"tooling"|undefined{
 const value=environment?.[protocol.priorityEnvironment as string];
 return (protocol.priorityClasses as readonly string[]).includes(value??"")?value as "background"|"batch"|"interactive"|"speculative"|"tooling":undefined;
}

/** 🧬️ Whether one of the commands of a process ancestry (`Protocol.stageAncestorMarkers`: the wrapper a ready supervisor runs its stage commands under) belongs to a ready-supervisor stage: whatever such a stage starts is interactive without carrying the environment (a request queued by a process of older code, an environment that was dropped on the way).
 * @see hostStageRequestV1 */
export function hostStageAncestryV1(commands:readonly string[]):boolean{
 return commands.some(command=>(protocol.stageAncestorMarkers as readonly string[]).some(marker=>command.includes(marker)));
}

/** 🛂️ The request as it is recorded once when it queues: a batch request whose process descends from a ready-supervisor stage (`descends`) is recorded as interactive unless its own environment names the class (`explicit`), and no other process ever re-derives the class of a queued request. Pure.
 * @see hostStageAncestryV1 */
export function hostStageRequestV1(request:HostRequestV1,facts:Readonly<{descends:boolean;explicit:"background"|"batch"|"interactive"|"speculative"|"tooling"|undefined}>):HostRequestV1{
 return request.priority==="batch"&&facts.explicit===undefined&&facts.descends?Object.freeze({...request,priority:"interactive" as const}):request;
}

/** 📏️ Sizes the request of one named operation, or answers undefined when the operation is light and passes ungated; a priority named by the environment of the process replaces the class of the operation. A target that matches an envelope (a declared profile such as an end-to-end test) is a mandatory plan (`mandatoryPlan`): its fixed block and one worker at the declared memory are never clamped to a share of the host nor reduced, so a host that cannot give them refuses it (`never`) instead of running it undersized.
 * @see ../🧪️tests/📐️scaling/🟦️.ts */
export function sizeHostRequestV1(policy:HostCapacityPolicyV1,input:Readonly<{id:string;operation:string;preferredJobs?:number;kinds?:readonly HostActionKindV1[];targets?:readonly string[];host?:Pick<HostSampleV1,"totalMegabytes">;environment?:Readonly<Record<string,string|undefined>>}>):HostRequestV1|undefined{
 const found=policy.operations.find(row=>row.name===input.operation);
 if(!found)return undefined;
 const named=hostEnvironmentPriorityV1(input.environment),operation=named==="interactive"||named==="speculative"||named==="background"||named==="tooling"?{...found,priority:named}:found;
 const reach=input.host===undefined?Infinity:Math.max(operation.minimumMegabytes??0,Math.floor(Math.max(0,input.host.totalMegabytes-hostFloorMegabytesV1(policy,input.host))*policy.estimates.maximumShareBasisPoints/10000)),fixed=Math.min(operation.fixedMegabytes,reach);
 if(operation.shape==="fixed")return requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({id:input.id,operation:operation.name,priority:operation.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:fixed,perJobMegabytes:0,cpuPerJob:operation.cpu,...operation.prerequisite===true?{prerequisite:true}:{},...operation.minimumMegabytes===undefined?{}:{minimumMegabytes:operation.minimumMegabytes}}));
 const kinds=[...new Set<HostActionKindV1>([...operation.kind?[operation.kind]:input.kinds??[],"build"])],rows:HostResourceV1[]=[...kinds.map(kind=>policy.kinds[kind]),...policy.envelopes.filter(row=>(input.targets??[]).some(target=>new RegExp(row.pattern,"u").test(target)))];
 const declared=Math.max(...rows.map(row=>row.megabytes)),mandatory=rows.length>kinds.length,whole=operation.fixedMegabytes+declared,perJob=mandatory?declared:Math.min(declared,Math.max(policy.estimates.minimumMegabytes,reach-fixed));
 return requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({id:input.id,operation:operation.name,priority:operation.priority,minimumJobs:1,preferredJobs:Math.max(1,Math.min(input.preferredJobs??1,protocol.maximumJobs)),fixedMegabytes:mandatory?operation.fixedMegabytes:fixed,perJobMegabytes:perJob,...perJob<declared?{envelopePerJobMegabytes:declared}:{},cpuPerJob:Math.max(...rows.map(row=>row.cpu)),...mandatory?{mandatoryPlan:true,minimumMegabytes:whole}:operation.minimumMegabytes!==undefined&&operation.minimumMegabytes<fixed+perJob?{minimumMegabytes:operation.minimumMegabytes}:{}}));
}

/** 📐️ What a resident graph reservation asks for: the wanted memory, the least it accepts, an independent reduced start, its head-of-line age and its expected duration. Mirrors `GraphPlanSizing` of the Rust run request. */
export type HostGraphPlanSizingV1=Readonly<{wantedMegabytes:number;minimumMegabytes?:number;floorMegabytes?:number;queuedSinceMs?:number;expectedMilliseconds?:number}>;

/** 🏡️ Builds the request of one resident graph reservation: a single interactive job retaining the wanted memory, payable down to the minimum or the independent floor. Mirrors `Request::graph_plan`; the shared cases are `🧭️run/🧪️tests/graph-paid.json`.
 * @see graphPlanBookingV1 */
export function graphPlanRequestV1(id:string,sizing:HostGraphPlanSizingV1):HostRequestV1{
 const{wantedMegabytes,minimumMegabytes,floorMegabytes,queuedSinceMs,expectedMilliseconds}=sizing;
 if(!(wantedMegabytes>0)||(minimumMegabytes!==undefined&&minimumMegabytes>wantedMegabytes)||(floorMegabytes!==undefined&&(minimumMegabytes===undefined||floorMegabytes>minimumMegabytes)))throw refuseProcessV1("invalid","build.invalid-graph-plan-sizing");
 return requireHostCapacityV1<HostRequestV1>("Request",{id,operation:"graph-plan",label:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:wantedMegabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,
  ...minimumMegabytes===undefined?{}:{minimumMegabytes},...floorMegabytes===undefined?{}:{floorMegabytes},...queuedSinceMs===undefined?{}:{queuedSinceMs},...expectedMilliseconds===undefined?{}:{expectedMilliseconds}});
}

/** 🧾️ Projects the physically paid memory of a graph reservation into its plan; the payment must lie between the least the sizing accepts (floor, else minimum, else the wanted memory) and the wanted memory. Mirrors `Request::graph_plan_booking`. */
export function graphPlanBookingV1(policy:HostCapacityPolicyV1,id:string,sizing:HostGraphPlanSizingV1,totalMegabytes:number,paidMegabytes:number):HostPlanV1{
 graphPlanRequestV1(id,sizing);
 const least=sizing.floorMegabytes??sizing.minimumMegabytes??sizing.wantedMegabytes;
 if(paidMegabytes<least||paidMegabytes>sizing.wantedMegabytes)throw refuseProcessV1("invalid","build.graph-booking-outside-the-paid-range");
 return requireHostCapacityV1<HostPlanV1>("Plan",{version:1,id,jobs:1,cpu:1,memoryMegabytes:paidMegabytes,fixedMegabytes:0,floorMegabytes:hostFloorMegabytesV1(policy,{totalMegabytes})});
}

/** 🎁️ Renders an admitted request into the tool-neutral envelope: jobs, cores, and the memory the jobs may hold beside the fixed block; the envelope per job is the default size (`envelopePerJobMegabytes`) when a learned estimate shrank the reservation, so a build tool is never starved by an estimate. */
export function planHostCapacityV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">,request:HostRequestV1,jobs:number):HostPlanV1{
 if(!Number.isSafeInteger(jobs)||jobs<request.minimumJobs||jobs>request.preferredJobs)throw hostCapacityErrorV1("planJobs");
 return requireHostCapacityV1<HostPlanV1>("Plan",Object.freeze({version:1,id:request.id,jobs,cpu:jobs*request.cpuPerJob,memoryMegabytes:jobs*(request.envelopePerJobMegabytes??request.perJobMegabytes),fixedMegabytes:request.fixedMegabytes,floorMegabytes:hostFloorMegabytesV1(policy,host)}));
}

/** 🗣️ Picks the message language by the shared language rule; no language is assumed. */
export function resolveHostCapacityLanguageV1(environment:Readonly<Record<string,string|undefined>>,osLanguages?:OsLanguageListV1):"en"|"de"{
 return resolveLanguageV1(["en","de"],[],environment,osLanguages).language as "en"|"de";
}

/** 🖨️ Fills one catalogue message of the chosen language; unknown placeholders stay visible. */
export function formatHostCapacityV1(language:"en"|"de",name:"waiting"|"admitted"|"estimated"|"phased"|"quiet"|"quietFollowUp"|"upgrading"|"rebooking"|"upgraded"|"upgradedUnchanged"|"upgradedPartly"|"upgradedReduced"|"upgradeWithdrawn"|"grantQuiet"|"grantIdle"|"grantOrphaned"|"deadlockCycle"|"grantReclaimable"|"grantReleased"|"waiterUpgrade"|"reduced"|"shrunk"|"shrunkStopped"|"pastDeadline"|"blockerSelf"|"lent"|"backfilled"|"backfilledCold"|"reducedGrows"|"grown"|"override"|"unsatisfiable"|"bypassed"|"status"|"grant"|"grantLent"|"waiter"|"handover"|"adopted"|"handoverRefused"|"treeUnobserved"|"footprintFallback"|"countersPartial"|"availableUnread"|"blocker"|"waitReport"|"etaIn"|"etaNow"|"etaUnknown"|"blockerHost"|"waitingAgain"|"waitingShort"|"waitingUnreachable"|"waitingBudget"|"waitingLane"|"waitingCharge"|"foreignGrant"|"grantForeign"|"preempting"|"preempted"|"preemptingClass"|"pausingClass"|"preemptedClass"|"pausedClass"|"resumedClass"|"queueWaited"|"nestedLease",values:Readonly<Record<string,string|number>>):string{
 return fillHostCapacityV1(schema.definitions.Messages.const[language][name],values);
}

/** 🔤️ Fills the placeholders of one catalogue text; unknown placeholders stay visible. */
function fillHostCapacityV1(text:string,values:Readonly<Record<string,string|number>>):string{
 return text.replace(/\{([a-z]+)\}/gu,(match,key:string)=>key in values?String(values[key]):match);
}

/** 🚨️ Names of the catalogue errors a refused host capacity value, plan or platform raises. */
export type HostCapacityErrorV1=keyof typeof schema.definitions.Messages.const.en.errors;

/** 🌐️ Fills one catalogue error of the chosen language; `{detail}` carries the first finding of the schema validator. */
export function formatHostCapacityErrorV1(language:"en"|"de",name:HostCapacityErrorV1,values:Readonly<Record<string,string|number>>={}):string{
 return fillHostCapacityV1(schema.definitions.Messages.const[language].errors[name],values);
}

/** ❌️ Builds the error of one refusal in the language of the environment, so every diagnostic of the gate speaks English or German like its progress lines. */
export function hostCapacityErrorV1(name:HostCapacityErrorV1,values:Readonly<Record<string,string|number>>={},environment:Readonly<Record<string,string|undefined>>=process.env):Error{
 return hostCapacityRefusalV1(resolveHostCapacityLanguageV1(environment),name,values);
}

/** 🚫️ The typed refusal in one language, with the measured numbers (`values`) a caller shrinks its request by.
 * @see HostCapacityRefusedV1 */
export function hostCapacityRefusalV1(language:"en"|"de",name:HostCapacityErrorV1,values:Readonly<Record<string,string|number>>={}):Error{
 return new HostCapacityRefusedV1(name,formatHostCapacityErrorV1(language,name,values),Object.freeze({en:formatHostCapacityErrorV1("en",name,values),de:formatHostCapacityErrorV1("de",name,values)}),Object.freeze({...values}));
}

/** 🚫️ The typed refusal of the capacity gate: a request the host cannot or will not admit (memory never fits, queue full, a grant of an enclosing command too small). The CLI boundary renders `texts` in the chosen language and exits with `exitCode` (1, or `Protocol.retryableExitCode` for a refusal that is listed in `Protocol.retryableRefusals`: the live-tree exit the retry wrappers resubmit), never as an internal fault and never with exit 0, in every layer (door, resident service, capacity wrapper, restart supervisor).
 * @see ../../../🗣️language/📣️progress/🧬️schema/🔣️.json class `host-capacity` */
export class HostCapacityRefusedV1 extends Error{
 readonly texts:Readonly<{en:string;de:string}>;
 readonly refusal:HostCapacityErrorV1;
 readonly values:Readonly<Record<string,string|number>>;
 readonly exitCode:number;
 constructor(refusal:HostCapacityErrorV1,message:string,texts:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string|number>>=Object.freeze({})){super(message);this.name="HostCapacityRefused";this.refusal=refusal;this.texts=texts;this.values=values;this.exitCode=(protocol.retryableRefusals as readonly string[]).includes(refusal)?protocol.retryableExitCode:1;}
}

/** 💤️ One thing a waiting request stands behind: its label, whether it runs, is projected for admission, is quiet, waits to grow or waits ahead, its jobs and its committed or requested megabytes. */
export type HostBlockerV1=Readonly<{label:string;state:"running"|"projected"|"growing"|"quiet"|"waiting";jobs:number;megabytes:number}>;

/** 📛️ Names what a request that waits in `evaluation` stands behind, decided by its reason: for `memory` the live grants by their committed megabytes, for `load` the grants by their cores, for `ramp` the grants occupying a ramp slot, each with earlier projected admissions, for `quiet-limit` the quiet grants and for `queue-order` the requests waiting ahead; a lent grant and the request's own grant never count. Results are largest first, at most `limit`; host-only reasons have none.
 * @see ../🧪️tests/🧾️blockers/🐍️oracle/🐍️.py */
export function hostBlockersV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],evaluation:HostEvaluationV1,id:string,nowMs:number,limit:number=3):readonly HostBlockerV1[]{
 const position=evaluation.decisions.findIndex(row=>row.id===id),mine=evaluation.decisions[position];
 if(mine===undefined||mine.verdict!=="wait")return Object.freeze([]);
 const idleAtGate=(grant:HostGrantV1)=>hostIdleAtGateV1(policy,grant,nowMs);
 const ramping=(grant:HostGrantV1)=>grant.quiet!==true&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(grant.rampMilliseconds??policy.memory.rampMilliseconds);
 const active=ledger.filter(grant=>grant.lentSinceMs===undefined),grants=active.filter(grant=>grant.id!==id);
 const booked=(grant:HostGrantV1)=>retainsHostReservationV1(grant)?grant.reservedMegabytes:ramping(grant)?keptHostMegabytesV1(policy,grant,nowMs):0;
 const credits=observedTreeCreditsV1(active,booked);
 const committed=(grant:HostGrantV1)=>{
  const resident=credits.get(grant)??grant.observedMegabytes;
  return retainsHostReservationV1(grant)||ramping(grant)?Math.max(booked(grant),resident??0):resident??unobservedHostMegabytesV1(policy,grant,nowMs)??grant.reservedMegabytes;
 };
 const growing=new Set(waiters.filter(waiter=>waiter.upgrade===true).map(waiter=>waiter.request.id));
 const ofGrant=(grant:HostGrantV1,megabytes:number):HostBlockerV1=>Object.freeze({label:grant.label??`${grant.operation} ${grant.id.slice(0,6)}`,state:grant.quiet===true?growing.has(grant.id)?"growing" as const:"quiet" as const:"running" as const,jobs:grant.jobs,megabytes});
 const ahead=evaluation.decisions.slice(0,position).filter(row=>row.verdict==="wait").flatMap(row=>waiters.filter(waiter=>waiter.request.id===row.id).slice(0,1)).map(waiter=>Object.freeze({label:waiter.request.label??`${waiter.request.operation} ${waiter.request.id.slice(0,6)}`,state:"waiting" as const,jobs:waiter.request.minimumJobs,megabytes:waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes}));
 const admitted=evaluation.decisions.slice(0,position).filter(row=>row.verdict==="admit"&&!ledger.some(grant=>grant.id===row.id)).flatMap(row=>waiters.filter(waiter=>waiter.request.id===row.id).slice(0,1).map(waiter=>Object.freeze({blocker:Object.freeze({label:waiter.request.label??`${waiter.request.operation} ${waiter.request.id.slice(0,6)}`,state:"projected" as const,jobs:row.jobs,megabytes:row.reservedMegabytes}),slot:waiter.request.rampSlot===true})));
 const rows=(mine.reason==="memory"||mine.reason==="starved")?[...grants.map(grant=>ofGrant(grant,committed(grant))),...admitted.map(row=>row.blocker)]:mine.reason==="load"?[...grants.filter(grant=>grant.cpu>0).map(grant=>ofGrant(grant,committed(grant))),...admitted.map(row=>row.blocker)]:mine.reason==="ramp"?[...grants.filter(grant=>grant.rampSlot===true&&ramping(grant)&&!idleAtGate(grant)).map(grant=>ofGrant(grant,committed(grant))),...admitted.filter(row=>row.slot).map(row=>row.blocker)]:mine.reason==="quiet-limit"?grants.filter(grant=>grant.quiet===true).map(grant=>ofGrant(grant,committed(grant))):mine.reason==="queue-order"?ahead:[];
 const key=(row:HostBlockerV1)=>mine.reason==="load"?row.jobs:row.megabytes;
 return Object.freeze([...rows].sort((left,right)=>key(right)-key(left)||(left.label<right.label?-1:left.label>right.label?1:0)).slice(0,limit));
}

/** 🗂️ Renders what a waiter stands behind in the chosen language: each blocker as `label (state, jobs, megabytes)`, or the host itself when nothing of ours holds it back. */
export function describeHostBlockersV1(language:"en"|"de",blockers:readonly HostBlockerV1[]):string{
 const messages=schema.definitions.Messages.const[language];
 return blockers.length===0?messages.blockerHost:blockers.map(row=>fillHostCapacityV1(messages.blocker,{label:row.label,state:messages.blockerStates[row.state],jobs:row.jobs,megabytes:row.megabytes})).join(", ");
}

/** 🪧️ What the last written line of one waiting admission stood for: its reason, the blockers it named (`blockerKeyV1`), whether it was past its wait limit and when it was written. */
export type HostWaitNoticeStateV1=Readonly<{reason:string;blockers:string;pastDeadline:boolean;writtenAtMs:number}>;

/** 🪧️ How one waiting admission reports itself at a progress tick: `full` (the whole line) on its first tick and on every change of reason, blockers or wait limit, `again` (the short line that only keeps the wait alive for a supervisor that reads the log) when `Protocol.waitNoticeMilliseconds` passed since the last written line, `none` otherwise; the typed progress event of the tick is published whatever this says. A pure function.
 * @see ../🧪️tests/🪧️wait-notice/🟦️.ts */
export function hostWaitNoticeV1(previous:HostWaitNoticeStateV1|undefined,facts:Readonly<{reason:string;blockers:string;pastDeadline:boolean;nowMs:number}>,heartbeatMilliseconds:number=protocol.waitNoticeMilliseconds):"full"|"again"|"none"{
 if(previous===undefined||previous.reason!==facts.reason||previous.blockers!==facts.blockers||previous.pastDeadline!==facts.pastDeadline)return"full";
 return facts.nowMs-previous.writtenAtMs>=heartbeatMilliseconds?"again":"none";
}

/** 🪧️ The identity of what a waiter stands behind, for `hostWaitNoticeV1`: the state and label of each blocker, not the megabytes and jobs that move on every sample. */
export const blockerKeyV1=(blockers:readonly HostBlockerV1[]):string=>blockers.map(row=>row.state+":"+row.label).join("|");

/** ⌛️ Names a wait or override reason in the chosen language. */
export function describeHostReasonV1(language:"en"|"de",reason:Exclude<HostReasonV1,"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">):string{
 return schema.definitions.Messages.const[language].reasons[reason];
}

/** 🧺️ The memory held by everything the gate did not grant: what the machine uses (total minus available) beyond what the live grants hold, a grant counted by what its process tree observably holds and, while unobserved, by its reservation, so nothing is counted twice; a lent grant holds nothing. */
export function unmanagedHostMegabytesV1(host:Pick<HostSampleV1,"totalMegabytes"|"availableMegabytes">,ledger:readonly (Pick<HostGrantV1,"observedMegabytes"|"reservedMegabytes"|"lentSinceMs">&Partial<Pick<HostGrantV1,"pid"|"bootAtMs"|"startMs"|"observedTree"|"foreign">>)[]):number{
 const managed=observedTreeTotalsV1(ledger.filter(grant=>grant.lentSinceMs===undefined),grant=>grant.reservedMegabytes);
 return Math.max(0,host.totalMegabytes-host.availableMegabytes-managed);
}

/** 🧮️ The sample with the unmanaged memory measured against the live grants, so admission divides only what is left of the machine after the agents, editors and watchers that run beside the gate. One source: the kernel's available memory. What the warden measures as foreign footprint (the desktop app, its git, browsers, shells, including the compressed and swapped pages and the file-backed memory that `availableMegabytes` already excludes) is a trend and guard signal of the warden, never subtracted here a second time: headroom is the available memory above the floor less what our own grants reserved and not yet hold.
 * @see ../🧪️tests/🪑️foreign-accounting/🟦️.ts */
export function withUnmanagedHostV1(host:HostSampleV1,ledger:readonly HostGrantV1[]):HostSampleV1{
 return Object.freeze({...host,unmanagedMegabytes:unmanagedHostMegabytesV1(host,ledger)});
}

/** 🛑️ A failed required refresh keeps the last measured timestamp and applies the hard admission hold.
 * @see ../🧪️tests/🕰️stale-sample/🟦️.ts */
export function unavailableHostSampleV1(host:HostSampleV1):HostSampleV1{return Object.freeze({...host,pressure:"critical",counters:"partial"});}

/** ⏳️ The one line an admitted request prints when it stood in the machine queue for at least one progress interval (a shorter wait wrote no waiting line, so it says nothing): how long it waited, so the time is not mistaken for the work that follows. `undefined` for a short wait. A pure function that every language ports as written.
 * @see ../🧪️tests/⏳️queue-wait/🐍️.py */
export function hostQueueWaitedLineV1(language:"en"|"de",operation:string,waitedMilliseconds:number,progressMilliseconds:number):string|undefined{
 return waitedMilliseconds<progressMilliseconds?undefined:formatHostCapacityV1(language,"queueWaited",{operation,seconds:Math.floor(waitedMilliseconds/1000+0.5)});
}
