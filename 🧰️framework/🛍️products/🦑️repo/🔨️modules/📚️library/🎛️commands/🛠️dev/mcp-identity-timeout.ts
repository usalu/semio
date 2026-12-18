import schema from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧬️schema/🔣️.json" with {type:"json"};

/** ⏱️ The maximum lifetime of optional MCP source identity work. */
export const mcpIdentityMaximumMillisecondsV1=schema.definitions.Policy.const.identityMaximumMilliseconds;

/** 🎟️ Starts the identity budget only after admission. */
export function admittedMcpIdentityV1(signal:AbortSignal,maximumMilliseconds:number,admit:(body:()=>Promise<string|undefined>)=>Promise<string|undefined>,compute:(signal:AbortSignal)=>Promise<string|undefined>):Promise<string|undefined>{
 return admit(()=>boundedMcpIdentityV1(signal,maximumMilliseconds,compute));
}

/** ⏳️ Bounds optional identity work while joining its cancellation before returning. */
export async function boundedMcpIdentityV1(signal:AbortSignal,maximumMilliseconds:number,compute:(signal:AbortSignal)=>Promise<string|undefined>):Promise<string|undefined>{
 signal.throwIfAborted();
 if(!Number.isSafeInteger(maximumMilliseconds)||maximumMilliseconds<1)throw Error("Finite MCP identity budget required");
 const timeout=new AbortController(),timer=setTimeout(()=>timeout.abort(),maximumMilliseconds),active=AbortSignal.any([signal,timeout.signal]);
 try{const value=await compute(active);signal.throwIfAborted();return timeout.signal.aborted?undefined:value;}catch(error){signal.throwIfAborted();if(timeout.signal.aborted)return undefined;throw error;}finally{clearTimeout(timer);}
}
