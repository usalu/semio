import {resolve} from "node:path";

/** 🏠️ Limits the worker blob cache by the budget belonging to its exact declared home. */
export function remoteExecutionHomeBlobLimitV1(maximumBytes:number,home:string,declared:Readonly<{directory:string;budgetBytes:number|null}>):number{
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<0)throw Error("Valid worker blob limit required");
 if(resolve(home)!==resolve(declared.directory)||declared.budgetBytes===null)return maximumBytes;
 if(!Number.isSafeInteger(declared.budgetBytes)||declared.budgetBytes<0)throw Error("Valid worker home budget required");
 return Math.min(maximumBytes,declared.budgetBytes);
}
