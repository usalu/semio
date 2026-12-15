/** 🪪️ The identity of one part of a closure's support (the rows one module node observed, or the rows of one shared computation): the digest of its row keys, kept per array, so a part shared by thousands of closures is identified once. The settler and the walk children use this one function, so a child names a part the parent already holds by its id alone. */
export function partIdOfV1(rows: any): any;
/** 📏️ How many walk children this process may run: the granted processors minus the one the parent uses, as many as the granted memory carries after the reserve, never more than the policy maximum; below two there is no farm. A syscall-bound walk gains from every child, so the host load is not subtracted: the grant is what the scheduler admitted.
 * @param {{cpus:number;availableBytes:number;reserveBytes?:number}} capacity */
export function walkFarmSizeV1(capacity: {
    cpus: number;
    availableBytes: number;
    reserveBytes?: number;
}, policy?: Readonly<{
    version: number;
    maximumChildren: number;
    childBytes: number;
    afterDerivations: number;
    startTimeoutMilliseconds: number;
    requestTimeoutMilliseconds: number;
    failuresToStop: number;
    recycleBytes: number;
    roundResetEvery: number;
    environment: string;
    disabledValue: string;
    batch: number;
    marker: string;
    idleMilliseconds: number;
    recipesAfter: number;
    recipeStartWaitMilliseconds: number;
}>): number;
/**
 * 🏭️ Walks closure questions in child processes (`./👷️child`) so independent closures run on several processors: `derive(row, signal)` answers `{fact, parts:[{id, rows?}]}` (a part the child already sent to this parent comes by its id alone, so a closure of a hundred thousand rows costs the wire a few kilobytes) or rejects with code `WALK_FARM_*` so the caller walks the question itself. At most `size` children, started on demand, each fed up to `policy.batch` questions at once so it never waits for a round trip; a child that dies, stalls past the request limit or ends on memory is replaced on the next request; a child whose stdin closes ends, so none outlives the parent. Messages are lines `<marker>{json}`; anything else a child prints is ignored.
 * @see ./🧬️schema/🔣️.json
 * With `launch` (the captured launch of the implementation the parent runs from) every child starts from that same snapshot and serves its role, so what it imports and reads answers from the snapshot of the parent and never from files a peer edits meanwhile; `module` (a file) cannot be handed over, so a captured child names a registered `moduleName` instead and a farm given a `module` without one starts from the files.
 * @param {{root:string;size:number;module?:string;moduleName?:string;launch?:{command:string;arguments:readonly string[];environment:Readonly<Record<string,string>>;implementation:string;text:()=>string}|null;spawn?:typeof nodeSpawn;policy?:typeof WALK_FARM_V1;lease?:{release():void};speed?:number;environment?:Record<string,string>}} options
 */
export function createWalkFarmV1({ root, size, module, moduleName, launch, spawn, policy, lease, speed, environment }: {
    root: string;
    size: number;
    module?: string;
    moduleName?: string;
    launch?: {
        command: string;
        arguments: readonly string[];
        environment: Readonly<Record<string, string>>;
        implementation: string;
        text: () => string;
    } | null;
    spawn?: typeof nodeSpawn;
    policy?: typeof WALK_FARM_V1;
    lease?: {
        release(): void;
    };
    speed?: number;
    environment?: Record<string, string>;
}): Readonly<{
    size: number;
    batch: number;
    warm(): void;
    ready: () => boolean;
    whenReady: (milliseconds: any) => Promise<any>;
    derive: (row: any, signal?: any) => Promise<any>;
    stats: () => {
        started: number;
        answered: number;
        failed: number;
        recycled: number;
        bytes: number;
        children: number;
        byPid: any;
    };
    close(): void;
}>;
/** 🪢️ How many walk children the memory plan of this process leaves: the same bound the project farm obeys (`planFarmWorkersV1`: the whole process tree stays within the tree share of the physical memory, and the cut of a load that grew too big, `SEMIO_GRAPH_CUT_CONCURRENCY`, caps it), with a child costing `childBytes`; Infinity where the plan has no limit (a machine that serves the fleet). The granted memory alone sized the farm to eight children on a 16 GB worker, whose tree then stood at about 10 GB during the verification and was refused although the work could not be cut any further.
 * @param {{environment?:Record<string,string|undefined>;hostMegabytes?:number;residentMegabytes?:number;policy?:typeof WALK_FARM_V1}} [options] */
export function walkFarmCapV1({ environment, hostMegabytes, residentMegabytes, policy }?: {
    environment?: Record<string, string | undefined>;
    hostMegabytes?: number;
    residentMegabytes?: number;
    policy?: typeof WALK_FARM_V1;
}): number;
/** 🧮️ Takes the walk children of a farm from the one memory plan of the process tree (`reserveFarmV1`, kind `walk-farm`): `wanted` children, fewer where the project farm, the cut or the share leave less; `yield` is called when the project farm needs the memory back. The farm hands the lease to `createWalkFarmV1`, which releases it at its close.
 * @param {number} wanted @param {{yield?:()=>void;environment?:Record<string,string|undefined>;hostMegabytes?:number;residentMegabytes?:number;policy?:typeof WALK_FARM_V1}} [options] */
export function reserveWalkFarmV1(wanted: number, { yield: onYield, environment, hostMegabytes, residentMegabytes, policy }?: {
    yield?: () => void;
    environment?: Record<string, string | undefined>;
    hostMegabytes?: number;
    residentMegabytes?: number;
    policy?: typeof WALK_FARM_V1;
}): Readonly<{
    workers: number;
    release(): void;
}>;
/** 🎟️ Binds the capacity the shared farm of closure recipes is sized from (the grant the scheduler admitted to this process). */
export function bindWalkFarmCapacityV1(source: any): void;
/**
 * 🏭️ Walks one shared closure entry (a recipe: the command, target or provider closures that owners resolve) in a walk child instead of on the event loop of this process: `{value, rows, layers, sidecar}` (the in-process detached walk plus the walk facts and members of its layers), or `undefined` (farm off, fewer than two children granted, the first `after` recipes of a process, any child failure) so the caller walks it itself. The farm is shared by every caller of the process, lives while recipes keep coming and closes after `policy.idleMilliseconds` without one; the parent only parses the answer and stores it.
 * @param {string} workspaceRoot @param {unknown} recipe @param {{module?:string;launch?:{command:string;arguments:readonly string[];environment:Readonly<Record<string,string>>;implementation:string;text:()=>string}|null;size?:number;after?:number;providerDesignation?:string;spawn?:typeof nodeSpawn}} [options]
 */
export function offloadClosureRecipeV1(workspaceRoot: string, recipe: unknown, options?: {
    module?: string;
    launch?: {
        command: string;
        arguments: readonly string[];
        environment: Readonly<Record<string, string>>;
        implementation: string;
        text: () => string;
    } | null;
    size?: number;
    after?: number;
    providerDesignation?: string;
    spawn?: typeof nodeSpawn;
}): Promise<{
    value: any;
    sidecar: any;
    rows: any;
    layers: any;
}>;
/** 🏭️ The declared limits of the closure walk farm; the schema file is the single source. */
export const WALK_FARM_V1: Readonly<{
    version: number;
    maximumChildren: number;
    childBytes: number;
    afterDerivations: number;
    startTimeoutMilliseconds: number;
    requestTimeoutMilliseconds: number;
    failuresToStop: number;
    recycleBytes: number;
    roundResetEvery: number;
    environment: string;
    disabledValue: string;
    batch: number;
    marker: string;
    idleMilliseconds: number;
    recipesAfter: number;
    recipeStartWaitMilliseconds: number;
}>;
export function walkFarmOffV1(environment?: NodeJS.ProcessEnv): boolean;
export function walkFarmCapacityV1(): {
    cpus: number;
    availableBytes: number;
};
export function recipeFarmStatsV1(): any[];
import { spawn as nodeSpawn } from "node:child_process";
