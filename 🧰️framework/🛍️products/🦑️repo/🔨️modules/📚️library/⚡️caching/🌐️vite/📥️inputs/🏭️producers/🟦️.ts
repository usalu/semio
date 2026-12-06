import {runRepositoryCommand} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {buildBudgetMs} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ViteInputProducePortV1} from "../🔬️census/🟦️.ts";

/** 🏭️ Schedules each missing producer as its normal `repo run <target>`, one after the other under the admitted invocation, so the build cache decides what is already fresh. */
export function repositoryViteInputProducePortV1(invocation:ScriptInvocation,workspace:string):ViteInputProducePortV1{
 return async(targets,control)=>{for(const target of targets){control.signal.throwIfAborted();await runRepositoryCommand(invocation,"repo",["run",target],workspace,"vite-input-producer:"+target,{version:1,maximumElapsedMilliseconds:buildBudgetMs(),output:null});}};
}
