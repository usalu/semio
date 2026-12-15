/** 🚧️ Marks this whole process as the parent of a read for as long as `alive()` answers true (a farm exists); answers the function that removes the mark. A read marks only its own computation with {@link withReadParentScopeV1}, so the other flows of the same process (a generation answering a question while the read runs) are never refused. While marked, {@link assertNotReadParentV1} refuses every computation that belongs to a farm child.
 * @see ./🧬️schema/🔣️.json */
export function markReadParentV1(alive?: () => boolean): () => void;
/** 🚧️ Runs `body` as the parent of one read: everything it starts, however deep and however late, is refused the computations of a farm child once the read arms its scope with the liveness of its farm (`scope.arm(alive)`, answers the function that disarms it). A flow of the same process that the read did not start is not in the scope.
 * @param {(scope: { arm: (alive: () => boolean) => () => void }) => Promise<unknown>} body */
export function withReadParentScopeV1(body: (scope: {
    arm: (alive: () => boolean) => () => void;
}) => Promise<unknown>): Promise<unknown>;
/** 🚧️ Whether the running flow is in the parent of a read that has a farm. */
export function readParentV1(): boolean;
/** 🛑️ Refuses a computation of kind `kind` (`infer`, `walk`, `resolve`, `derive`, `refs`) on `what` when the running flow is in the parent of a read that has a farm; nothing otherwise. */
export function assertNotReadParentV1(kind: any, what?: string): void;
/** 🔭️ Runs `body` as one look of the take pass: while the running flow is in the parent of a read that has a farm, every observed computation and every observed record inside it is counted ({@link readParentObservedCountsV1}); a look is a job of a farm child, so the count must stay zero.
 * @see ../../🕸️graph/📥️inference/📦️project-nodes/🔭️look-queue/🧪️tests/🟦️.ts */
export function withTakeLookScopeV1(body: any): any;
/** 🔭️ Counts one observed `computation` (`memoizedObservedComputationV1`: a directory visit, a closure walk) or `record` (a recorded file-system fact such as `existsSync`) that runs in the parent of a read inside a look of the take pass; nothing otherwise. */
export function noteObservedInReadParentV1(kind: any): void;
/** 🔭️ How many observed computations and records ran in the parent of this process inside looks of the take pass so far. */
export function readParentObservedCountsV1(): Readonly<{
    computations: number;
    records: number;
}>;
/** ⏳️ The line a queued job says while no child can take it, in both languages. */
export function queuedJobTextV1(project: any, reason: any): string;
