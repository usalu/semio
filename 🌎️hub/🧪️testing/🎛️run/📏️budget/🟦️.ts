import {TEST_LEVEL_BUDGET_MS,type TestLevel} from "../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🟦️.ts";
import {liveReleaseSelectionAcceptedV1} from "../🚪️acceptance/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const cad=schema.definitions.Policy.const.cadRoot;
export const HUB_CAD_ROOT_TEST_MILLISECONDS_V1=cad.testMilliseconds;
/** 🧭️ Selects the schema-owned execution route after exact CAD qualification. */
export function hubCadExecutionRouteV1(cadRoot:boolean):string{return cadRoot?cad.execution:schema.definitions.Policy.const.otherExecution;}
/** 📦️ Names the dependency workspace for the selected owned scenario. */
export function hubCadDependencyOwnerV1(cadRoot:boolean):string{return cadRoot?schema.definitions.Policy.const.cadDependencyOwner:schema.definitions.Policy.const.otherDependencyOwner;}
/** 📸️ Names private snapshot scope only for the exact release Original selection. */
export function hubCadSourceScopeV1(selected:boolean,mode:string,selection:readonly string[]):"private-snapshot"|"live"{const policy=schema.definitions.Policy.const.privateCadSource,index=selection.indexOf("--"),tail=index<0?[]:selection.slice(index+1);return selected&&mode===policy.buildMode&&((policy.acceptanceSelection==="pinned-release"&&liveReleaseSelectionAcceptedV1(selection))||(policy.selectionPrefix.every((value,i)=>selection[i]===value)&&tail.length===2&&tail[0]==="sqlite"&&tail[1]===`--testNamePattern=${cad.selector}`))?"private-snapshot":"live";}
/** ⏱️ The named CAD root test alone carries its declared finite budget beneath the existing Original. */
export function hubVitestBudgetsV1(request:Readonly<{scenario:string;backend:string|null;level:TestLevel;arguments:readonly string[]}>,enabled:boolean):Readonly<{cadRoot:boolean;testMs:number;phaseMs:number}>{
 const args=request.arguments,canonical=args[0]===`--testNamePattern=${cad.selector}`&&(args.length===1||args.length===2&&/^--reporter=(?:default|basic|dot|verbose)$/u.test(args[1]!)),cadRoot=enabled&&request.scenario==="two-client-document"&&request.backend==="sqlite"&&canonical;
 return cadRoot?{cadRoot,testMs:cad.testMilliseconds,phaseMs:cad.phaseMilliseconds}:{cadRoot,testMs:TEST_LEVEL_BUDGET_MS[request.level],phaseMs:TEST_LEVEL_BUDGET_MS[request.level]};
}
