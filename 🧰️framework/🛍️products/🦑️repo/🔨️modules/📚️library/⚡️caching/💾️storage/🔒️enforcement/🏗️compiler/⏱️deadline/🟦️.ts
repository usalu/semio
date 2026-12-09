import {buildPreparationBudgetMs,progressDeadlineCeilingPolicyV1,progressDeadlinePolicyV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";

/** ⏱️ Applies the Original native-child maximum only to an actual finite production scope; a release production scope lives on progress inside the `native-release` ceiling instead, because its cost is only known after planning. */
export function repositoryCompilerDeadlinePolicyV1(scope:"preparation"|"production",originalMaximum:number,environment:Readonly<Record<string,string|undefined>>,mode:"prototype"|"release"){
 if(scope==="production"&&mode==="release")return progressDeadlineCeilingPolicyV1("native-release",environment);
 return progressDeadlinePolicyV1("native-child",0,environment,{maximumMilliseconds:scope==="production"?originalMaximum:buildPreparationBudgetMs()});
}
