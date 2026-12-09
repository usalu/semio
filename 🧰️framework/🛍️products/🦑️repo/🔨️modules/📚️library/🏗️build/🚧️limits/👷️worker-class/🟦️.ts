import {UNIT_CEILING_POLICY_V1,carvingOfUnitV1,workerClassFitsV1,workerClassHoldableMegabytesV1,workerClassOfPolicyV1,type CompileBudgetPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import {limitsTextFitV1,limitsTextV1} from "../📖️texts/🟦️.ts";
import type {LimitsMeasureRowV1,LimitsReportV1} from "../🟦️.ts";

/** 👷️ The memory budget of the worker class the fleet is carved for (the 16 GB worker), read from the admission policy: the one source of the limits check, the land gate and the capacity admission defaults.
 * @see ../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json (`UnitCeilingPolicyV1.classes`) */
export type LimitsWorkerBudgetV1=Readonly<{name:string;physicalMegabytes:number;osReserveMegabytes:number;holdableMegabytes:number;unitMegabytes:number;finalLinkMegabytes:number;graphPlanMegabytes:number;fits:boolean}>;

/** 🧭️ The budget of the active worker class of `admission`. */
export function limitsWorkerBudgetV1(admission:CompileBudgetPolicyV1=UNIT_CEILING_POLICY_V1):LimitsWorkerBudgetV1{
 const budget=workerClassOfPolicyV1(admission);
 return {name:admission.workerClass,physicalMegabytes:budget.hostMegabytes,osReserveMegabytes:budget.osReserveMegabytes,holdableMegabytes:workerClassHoldableMegabytesV1(budget),unitMegabytes:budget.libraryMegabytes,finalLinkMegabytes:budget.finalMegabytes,graphPlanMegabytes:budget.graphPlanMegabytes,fits:workerClassFitsV1(budget)};
}

/** 🏔️ The budget of one compile unit by crate name (hyphens or underscores): the library budget of the class, raised to what the closed carving list, its families and the final-link list declare for the crate on any target; `listed` says the unit is known to exceed the class budget. */
export function limitsUnitBudgetV1(crate:string,admission:CompileBudgetPolicyV1=UNIT_CEILING_POLICY_V1):Readonly<{megabytes:number;listed:boolean}>{
 const name=crate.replace(/-/gu,"_"),base=workerClassOfPolicyV1(admission).libraryMegabytes,targets=new Set([...admission.carving.map(one=>one.target),...admission.families.map(one=>one.target),...admission.finalLinks.map(one=>one.target)]);
 const declared=[...targets].flatMap(target=>{const carved=carvingOfUnitV1(admission,{crate:name,target}),linked=admission.finalLinks.find(one=>one.crate===name&&one.target===target);return [carved?.budgetMegabytes??0,linked?.grantMegabytes??0];});
 const megabytes=Math.max(base,...declared);
 return {megabytes,listed:megabytes>base};
}

/** 🚫️ One unit a change newly pushes over its budget: the predicted peak before (`undefined` when it was below the warning share), after, and the budget it exceeds. */
export type LimitsBudgetRefusalV1=Readonly<{subject:string;kind:"estimate"|"predict";before:number|undefined;after:number;limit:number}>;

const predicted=(row:LimitsReportV1["rows"][number]):row is LimitsMeasureRowV1=>(row.kind==="estimate"||row.kind==="predict")&&row.status==="over";

/** 🚦️ The units a change newly pushes over the worker-class budget: every predicted row (`estimate`, `predict`) that is over after the change and was either not over before or grew by more than the declared tolerance. Recorded peaks are history, not caused by a change, and never refuse. */
export function limitsBudgetRefusalsV1(after:LimitsReportV1,before:LimitsReportV1|undefined,limits:typeof policy=policy):readonly LimitsBudgetRefusalV1[]{
 const known=new Map((before?.rows??[]).filter(predicted).map(row=>[row.kind+" "+row.subject,row.value]));
 return after.rows.filter(predicted).flatMap(row=>{
  const was=known.get(row.kind+" "+row.subject);
  return was===undefined||row.value*10000>was*(10000+limits.workerClass.growthBasisPoints)?[{subject:row.subject,kind:row.kind as "estimate"|"predict",before:was,after:row.value,limit:row.limit}]:[];
 });
}

/** 🖨️ One refusal line per unit in one language, with the budget facts of the worker class. */
export function limitsBudgetLinesV1(refusals:readonly LimitsBudgetRefusalV1[],language:"en"|"de",budget:LimitsWorkerBudgetV1=limitsWorkerBudgetV1()):readonly string[]{
 return refusals.map(row=>limitsTextFitV1(language,row.before===undefined?"land.over-budget-new":"land.over-budget",{status:limitsTextV1(language,"status.over"),subject:row.subject,before:row.before??0,value:row.after,limit:row.limit,workerClass:budget.name,physical:budget.physicalMegabytes,holdable:budget.holdableMegabytes}));
}
