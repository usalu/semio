//#region 🔁️BatchContract
/** Byte cost of the largest single move any retained cursor yields (a 512-byte UTF-8 text decode costs 4 bytes per byte plus 64): a batch stops while one more such move still fits the grant. */
export const RETAINED_BATCH_RESERVE_BYTES = 2_304;

/** Cost units one batched advance may spend before it hands the frame back, whatever the grant allows. */
export const RETAINED_BATCH_SOFT_BYTES = 8_192;

export type RetainedBatchGrant = { readonly maxItems: number; readonly maxBytes: number };
export type RetainedBatchStep<T> = { readonly done: true; readonly value: T; readonly bytes: number } | { readonly done: false; readonly bytes: number };
//#endregion 🔁️BatchContract

//#region 🔁️BatchedProgram
/** 🔁️ The cost a batch may reach before it hands the frame back under `grant`. */
export const retainedBatchLimit = (grant: RetainedBatchGrant): number => Math.min(RETAINED_BATCH_SOFT_BYTES, grant.maxBytes - RETAINED_BATCH_RESERVE_BYTES);

/** 🔁️ Runs a bounded cursor program for as many moves as one grant funds instead of one move per call.
 *
 * A retained cursor yields the byte cost of every move so the caller can meter it; before this every
 * move crossed the whole advance chain (intake, instance, wire, surface, cursor) and allocated a step
 * record, which dominated the cost of a patch of a few hundred bytes: a 2 KiB scene packet took 49 235
 * moves and 45 ms of chain overhead on the main thread. `grant.maxItems` is the move budget of one
 * advance: a grant of one item keeps the exact one-move step every cancellation prefix law drives, the
 * host intake grant of 256 items batches. Moves keep their exact order and cost; the batch stops at
 * `maxItems` moves or at `min(RETAINED_BATCH_SOFT_BYTES, grant.maxBytes - RETAINED_BATCH_RESERVE_BYTES)`
 * cost, so the summed cost never exceeds `grant.maxBytes` when each move costs at most the reserve.
 * https://tc39.es/ecma262/#sec-generator-objects */
export function advanceProgramBatch<T>(program: Generator<number, T, void>, grant: RetainedBatchGrant, fault?: string): RetainedBatchStep<T> {
  const limit = retainedBatchLimit(grant);
  let bytes = 0;
  for (let moves = 1; ; moves++) {
    const current = program.next();
    if (current.done) return { done: true, value: current.value, bytes };
    if (fault !== undefined && current.value > grant.maxBytes) throw new Error(fault);
    bytes += current.value;
    if (moves >= grant.maxItems || bytes > limit) return { done: false, bytes };
  }
}
//#endregion 🔁️BatchedProgram
