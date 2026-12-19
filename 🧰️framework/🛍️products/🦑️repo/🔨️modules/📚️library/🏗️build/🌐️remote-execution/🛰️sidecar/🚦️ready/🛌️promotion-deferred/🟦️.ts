/** 🛌️ Promotion deferred: a start that ends with exit 75 because its tooling promotion did not get its memory is no failed attempt of the stage. Pure functions over the declared policy.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const READY_DEFERRED_POLICY_V1=schema.definitions.Policy.const;
const policy=READY_DEFERRED_POLICY_V1;

const plainV1=(line:string):string=>line.replace(/\u001b\[[0-9;]*m/gu,"");

/** 🛌️ Whether a stage that ended with `exit` and these evidence lines was deferred for memory: the exit is the retry exit and a line matches a declared pattern (the deferral of the publication, or the statement that no sealed group covers the kernels). */
export function readyPromotionDeferredV1(exit:number|null,lines:readonly string[]):boolean{
 return exit===policy.exit&&lines.some(line=>policy.patterns.some(pattern=>new RegExp(pattern,"u").test(plainV1(line))));
}

/** ⏩️ When a deferred stage starts again: `retryMilliseconds` after it ended. */
export const readyDeferredRetryV1=(atMs:number):number=>atMs+policy.retryMilliseconds;

/** ⏳️ Whether a deferral that began at `sinceMs` persists: it lasted `persistMilliseconds` by `nowMs`. */
export const readyDeferredPersistingV1=(sinceMs:number,nowMs:number):boolean=>nowMs-sinceMs>=policy.persistMilliseconds;
