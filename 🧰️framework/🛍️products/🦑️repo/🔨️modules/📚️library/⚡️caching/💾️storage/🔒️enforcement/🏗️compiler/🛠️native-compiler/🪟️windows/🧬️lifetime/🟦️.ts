import { refuseCachingV1 } from "../../../../../../📖️texts/🟦️.ts";
import{ResourceLoanDeadlineExhaustedV1,withIssuedResourceOperationV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🧾️ Names every child of an aggregate failure with its message and cause chain, so the aggregate's own generic headline never hides why the consumer or the integrity recheck failed. */
export function describeAggregateChildrenV1(errors:readonly unknown[]):string{
 const chain=(error:unknown,depth:number):string=>{const text=error instanceof Error?error.message.slice(0,600):String(error);return depth<4&&error instanceof Error&&error.cause!==undefined?text+" <- "+chain(error.cause,depth+1):text;};
 return errors.map((error,index)=>"["+(index+1)+"] "+chain(error,0)).join("; ");
}

/** 🚨️ Whether a failure is only the full-partition refusal of the metered directory (marked `space`, probe `EDQUOT`): a ceiling of accounting that says nothing about the identity of the compiler tree. */
export function windowsCompilerCapacityOnlyV1(error:unknown):boolean{
 const value=error!==null&&typeof error==="object"?error as{space?:unknown;probe?:unknown}:undefined;
 return value?.space===true&&value.probe==="EDQUOT";
}
const warnCapacityV1=(error:unknown):void=>{process.stderr.write("The tooling partition is over its capacity ("+(error as Error).message+"); the finished compile is kept, the next writer is refused until it is relieved. | Die Tooling-Partition ist über ihrer Kapazität ("+(error as Error).message+"); der fertige Compile bleibt erhalten, der nächste Schreiber wird abgewiesen, bis sie entlastet ist.\n");};

function compilerLifetimeFailureV1(description:string,consumer:unknown,verification:unknown):unknown{
 if(consumer instanceof ResourceLoanDeadlineExhaustedV1&&verification instanceof ResourceLoanDeadlineExhaustedV1)return consumer;
 const errors=[consumer,verification];
 return new AggregateError(errors,description+": "+describeAggregateChildrenV1(errors));
}

/** 🪢️ Drains bounded checks during a real control lifetime without issuing provider authority. */
export async function withWindowsCompilerLifetimeV1<T>(control:ResourceLeaseControl,verify:()=>Promise<void>,body:(recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 checkResourceLeaseControl(control);let accepting=true,failedCheck=false,checkFailure:unknown;const pending=new Set<Promise<void>>();
 const recheck=():Promise<void>=>{if(!accepting||pending.size>=16){const error=refuseCachingV1("invalid","storage.live-bounded-windows-compiler-custody-required");if(accepting&&!failedCheck){failedCheck=true;checkFailure=error;}const refused=Promise.reject(error);void refused.catch(()=>{});return refused;}let task:Promise<void>;try{task=withIssuedResourceOperationV1(control,verify);}catch(error){if(!failedCheck){failedCheck=true;checkFailure=error;}const refused=Promise.reject(error);void refused.catch(()=>{});return refused;}pending.add(task);void task.then(()=>pending.delete(task),error=>{pending.delete(task);if(!failedCheck){failedCheck=true;checkFailure=error;}});return task;};
 await recheck();let failure:unknown,failed=false,result:T|undefined;try{result=await body(recheck);}catch(error){failed=true;failure=error;}accepting=false;await Promise.allSettled([...pending]);try{await withIssuedResourceOperationV1(control,verify);}catch(error){if(!failed&&windowsCompilerCapacityOnlyV1(error)){warnCapacityV1(error);return result!;}if(failed)throw compilerLifetimeFailureV1("Windows compiler consumer and integrity recheck failed",failure,error);throw error;}if(failedCheck&&!failed&&windowsCompilerCapacityOnlyV1(checkFailure)){warnCapacityV1(checkFailure);return result!;}if(failedCheck){if(failed&&!Object.is(failure,checkFailure))throw compilerLifetimeFailureV1("Windows compiler consumer and retained check failed",failure,checkFailure);throw checkFailure;}if(failed)throw failure;return result!;
}
