import assert from "node:assert/strict";
/** 🪪 Requires the failed old chain and a completed successful lock. */
export function admitBeforeSiteRecoveryV1(old:readonly string[],lock:string,code:number|null){assert.deepEqual(old,["failed","failed","failed"]);assert.equal(lock,"finished");assert.equal(code,0)}
/** 🔗 Runs exactly one successor at each step, stopping on failure or cancellation. */
export async function runBeforeSiteRecoveryV1(signal:AbortSignal,ports:{native:()=>Promise<string>;publication:(native:string)=>Promise<string>;site:(native:string,pub:string)=>Promise<string>}){signal.throwIfAborted();const native=await ports.native();signal.throwIfAborted();const publication=await ports.publication(native);signal.throwIfAborted();const site=await ports.site(native,publication);signal.throwIfAborted();return {native,publication,site}}
