import {buildPreparationBudgetMs,progressDeadlinePolicyV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";

/** ⏱️ Applies the Original native-child maximum only to an actual finite production scope. */
export function repositoryCompilerDeadlinePolicyV1(scope:"preparation"|"production",originalMaximum:number,environment:Readonly<Record<string,string|undefined>>){
 return progressDeadlinePolicyV1("native-child",0,environment,{maximumMilliseconds:scope==="production"?originalMaximum:buildPreparationBudgetMs()});
}
