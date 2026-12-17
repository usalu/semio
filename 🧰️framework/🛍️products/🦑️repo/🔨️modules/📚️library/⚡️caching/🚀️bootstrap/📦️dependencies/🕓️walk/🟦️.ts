import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The numbers of the report and the checkpoint of the ownership walk.
 * @see ./🧬️schema/🔣️.json */
export const OWNERSHIP_WALK_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The report line in both languages. */
export const OWNERSHIP_WALK_TEXTS_V1=schema.definitions.Texts.const;

/** 🕓️ What the walk remembers between two steps. */
export type OwnershipWalkStateV1=Readonly<{startMs:number;reportMs:number;reportCount:number;checkpointMs:number;checkpointCount:number;checkpointCostMs:number;checkpointTotalMs:number}>;
/** 📈️ The numbers of one report: steps so far, seconds since the start, steps per second since the start and since the last report. */
export type OwnershipWalkReportV1=Readonly<{operation:string;completedOperations:number;elapsedSeconds:number;perSecond:number;recentPerSecond:number;checkpointSeconds:number}>;
/** 🕓️ What one step asks for: the new state, a report line, a checkpoint of the settled listings. */
export type OwnershipWalkTickV1=Readonly<{state:OwnershipWalkStateV1;report?:OwnershipWalkReportV1;checkpoint?:true}>;

/** 🕓️ The state at the start of a walk. */
export const ownershipWalkStartV1=(nowMs:number):OwnershipWalkStateV1=>({startMs:nowMs,reportMs:nowMs,reportCount:0,checkpointMs:nowMs,checkpointCount:0,checkpointCostMs:0,checkpointTotalMs:0});

/** ⏱️ Records what the save that the last tick asked for took, so the next one waits for a multiple of it and the report names the total. */
export const ownershipWalkCheckpointedV1=(state:OwnershipWalkStateV1,durationMs:number):OwnershipWalkStateV1=>({...state,checkpointCostMs:Math.max(0,durationMs),checkpointTotalMs:state.checkpointTotalMs+Math.max(0,durationMs)});

/** 🕓️ Decides at one step (`count` steps completed at `nowMs`): a report when the report interval has passed, a checkpoint when the checkpoint interval (at least `checkpointCostFactor` times the last save) has passed and enough steps are new (the minimum and `checkpointGrowthRatio` of all steps). A pure function.
 * @see ./🧪️tests/🐍️.py */
export function ownershipWalkTickV1(state:OwnershipWalkStateV1,input:Readonly<{nowMs:number;operation:string;count:number}>,policy:typeof OWNERSHIP_WALK_POLICY_V1=OWNERSHIP_WALK_POLICY_V1):OwnershipWalkTickV1{
 const {nowMs,operation,count}=input;
 let next=state,report:OwnershipWalkReportV1|undefined,checkpoint=false;
 if(nowMs-state.reportMs>=policy.reportMilliseconds){
  const seconds=Math.max(0.001,(nowMs-state.startMs)/1000),recent=Math.max(0.001,(nowMs-state.reportMs)/1000);
  report={operation,completedOperations:count,elapsedSeconds:Math.round(seconds),perSecond:Math.round(count/seconds),recentPerSecond:Math.round((count-state.reportCount)/recent),checkpointSeconds:Math.round(state.checkpointTotalMs/1000)};
  next={...next,reportMs:nowMs,reportCount:count};
 }
 if(nowMs-state.checkpointMs>=Math.max(policy.checkpointMilliseconds,policy.checkpointCostFactor*state.checkpointCostMs)&&count-state.checkpointCount>=Math.max(policy.checkpointMinimumOperations,policy.checkpointGrowthRatio*count)){checkpoint=true;next={...next,checkpointMs:nowMs,checkpointCount:count};}
 return{state:next,...report===undefined?{}:{report},...checkpoint?{checkpoint:true as const}:{}};
}

/** ⏱️ Decides whether the continuation of the walk pays for its custody check, its progress publication and its yield to the event loop: the first call and then at most once per `advanceMilliseconds`, because a callback at every 64 steps made each step wait for a busy event loop (544 steps per second lately against 10 000 on an idle one) while the walk itself already stops at once when cancelled. A pure function.
 * @see ./🧪️tests/🐍️.py */
export const ownershipWalkAdvanceDueV1=(lastMs:number|null,nowMs:number,policy:typeof OWNERSHIP_WALK_POLICY_V1=OWNERSHIP_WALK_POLICY_V1):boolean=>lastMs===null||nowMs-lastMs>=policy.advanceMilliseconds;

/** 📣️ Publishes the first actual count, subsequent interval counts and a changed final count. */
export function createOwnershipProgressCadenceV1(now:()=>number):Readonly<{take(count:number,final?:boolean):number|undefined}>{
 let lastMs:number|null=null,lastCount:number|undefined;
 return Object.freeze({take(count:number,final=false){const current=now();if(lastMs!==null&&(final?count===lastCount:!ownershipWalkAdvanceDueV1(lastMs,current)))return undefined;lastMs=current;lastCount=count;return count;}});
}

/** 🗣️ The report as a human line in the language of the user. */
export function ownershipWalkLineV1(report:OwnershipWalkReportV1,language:"en"|"de"):string{
 return OWNERSHIP_WALK_TEXTS_V1[language].report.replace("{count}",String(report.completedOperations)).replace("{seconds}",String(report.elapsedSeconds)).replace("{rate}",String(report.perSecond)).replace("{recent}",String(report.recentPerSecond)).replace("{operation}",report.operation);
}
