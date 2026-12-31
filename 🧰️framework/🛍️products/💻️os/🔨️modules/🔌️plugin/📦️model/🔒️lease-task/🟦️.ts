import {AsyncLocalStorage} from "node:async_hooks";
import {withLeaseTaskV1} from "../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {carryContainedResourceAttemptV1} from "../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";

/** 🪢️ Captures the product lease parent before the compiler writer is acquired. */
export function captureComponentProductLeaseTaskV1(): <T>(body:()=>Promise<T>)=>Promise<T>{
 const fromCompilerStore=AsyncLocalStorage.snapshot();
 return body=>fromCompilerStore(carryContainedResourceAttemptV1(()=>withLeaseTaskV1(body)));
}
