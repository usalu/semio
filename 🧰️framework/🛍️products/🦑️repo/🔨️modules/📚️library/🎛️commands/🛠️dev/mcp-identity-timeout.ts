import schema from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧬️schema/🔣️.json" with {type:"json"};

/** ⏱️ The distinct admission and computation budgets of optional MCP source identity. */
export const mcpIdentityBudgetV1=Object.freeze({admissionMilliseconds:schema.definitions.Policy.const.identityAdmissionMilliseconds,computeMilliseconds:schema.definitions.Policy.const.identityComputeMilliseconds});

/** 🎟️ Bounds admission independently and starts the computation budget only once admitted. */
export async function admittedMcpIdentityV1(signal:AbortSignal,budget:Readonly<{admissionMilliseconds:number;computeMilliseconds:number}>,admit:(signal:AbortSignal,body:()=>Promise<string|undefined>)=>Promise<string|undefined>,compute:(signal:AbortSignal)=>Promise<string|undefined>):Promise<string|undefined>{
 signal.throwIfAborted();if(!Number.isSafeInteger(budget.admissionMilliseconds)||budget.admissionMilliseconds<1||!Number.isSafeInteger(budget.computeMilliseconds)||budget.computeMilliseconds<1)throw Error("Finite MCP identity budgets required");
 const timeout=new AbortController(),timer=setTimeout(()=>timeout.abort(),budget.admissionMilliseconds),queued=AbortSignal.any([signal,timeout.signal]);
 try{const value=await admit(queued,()=>{queued.throwIfAborted();clearTimeout(timer);return boundedMcpIdentityV1(queued,budget.computeMilliseconds,compute);});signal.throwIfAborted();return timeout.signal.aborted?undefined:value;}catch(error){signal.throwIfAborted();if(timeout.signal.aborted)return undefined;throw error;}finally{clearTimeout(timer);}
}

/** ⏳️ Bounds optional identity work while joining its cancellation before returning. */
export async function boundedMcpIdentityV1(signal:AbortSignal,maximumMilliseconds:number,compute:(signal:AbortSignal)=>Promise<string|undefined>):Promise<string|undefined>{
 signal.throwIfAborted();
 if(!Number.isSafeInteger(maximumMilliseconds)||maximumMilliseconds<1)throw Error("Finite MCP identity budget required");
 const timeout=new AbortController(),timer=setTimeout(()=>timeout.abort(),maximumMilliseconds),active=AbortSignal.any([signal,timeout.signal]);
 try{const value=await compute(active);signal.throwIfAborted();return timeout.signal.aborted?undefined:value;}catch(error){signal.throwIfAborted();if(timeout.signal.aborted)return undefined;throw error;}finally{clearTimeout(timer);}
}
