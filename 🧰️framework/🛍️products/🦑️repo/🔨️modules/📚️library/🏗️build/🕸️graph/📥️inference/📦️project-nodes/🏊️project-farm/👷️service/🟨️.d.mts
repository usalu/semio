/** 🔌️ Opens one worker session: the same inference implementation as the parent, memos of its own, and a staging directory of its own that nothing else writes to and that only the parent removes, once it saw this process exit (a worker recycled right after a job must leave the leaves of that job for the parent to adopt); serves under the sealed load authority its parent sent unless one of its own load rows conflicts with it, and answers the farm identity it serves under: the captured implementation it runs from, the identity its records are written under and the first conflicting rows. */
export function open(session: any, { slot, generation, megabytes }: {
    slot: any;
    generation: any;
    megabytes: any;
}): Promise<{
    conflicts: string[];
    implementation: string | null;
    records: string;
}>;
/** 🗃️ Runs `body` with the private staging directory `directory` as the graph data directory: a farm child holds no custody of the graph store of its parent, so what a job writes beside its answer (the optional program receipts of the closure resolution) goes to a private directory that the parent removes and recomputes when it needs it, never to the store. */
export function stagedWithinV1(directory: any, body: any): any;
/** ▶️ Infers one project into the staging directory under the key and scope its parent uses, and answers the names of the leaves it published (the record, the blocks and receipts it wrote and the pack files of its record store), its cpu time, `peakMegabytes` (the memory THIS process grew by while it inferred: its peak over its resident size at the start of the job) and `residentMegabytes` (the largest resident size it held, what the booking of the next child follows). */
export function run(job: any): Promise<any>;
/** 🧺️ The bytes of managed memory (heap in use plus external buffers) a farm child may keep after an owner: `retainedBasisPoints` of its reservation but at least `retainedMinimumMegabytes`; unbounded without a reservation. */
export function retainedBudgetBytesV1(megabytes: any, policy?: {
    version: number;
    languages: string[];
    workersEnvironment: string;
    planEnvironment: string;
    ownWorkers: number;
    workerMegabytes: number;
    minimumGrantedWorkers: number;
    phasesEnvironment: string;
    initEnvironment: string;
    minimumProjects: number;
    grantWaitMilliseconds: number;
    holdMilliseconds: number;
    idleCloseMilliseconds: number;
    missBasisPoints: number;
    projectsPerWorker: number;
    cpuReserve: number;
    maximumForcedWorkers: number;
    maximumRestarts: number;
    maximumAttempts: number;
    loopsPerWorker: number;
    recycleMemoryRatio: number;
    recycleGrowthRatio: number;
    recycleCeilingFactor: number;
    recycleAfterProjects: number;
    retainedBasisPoints: number;
    retainedMinimumMegabytes: number;
    initTimeoutMilliseconds: number;
    jobTimeoutMilliseconds: number;
    projectDeadlineMilliseconds: number;
    shutdownGraceMilliseconds: number;
    holdRecheckMilliseconds: number;
    queue: {
        lookMilliseconds: number;
        observeMilliseconds: number;
        warmMilliseconds: number;
        inferMilliseconds: number;
        perMegabyteMilliseconds: number;
        agingPerMille: number;
    };
    holdMeterMilliseconds: number;
    footprintMilliseconds: number;
    capClassPercents: number[];
    capHeadroomPercent: number;
    settleFootprintMilliseconds: number;
    terminateGraceMilliseconds: number;
    priority: {
        readFarm: number;
        fleetPool: number;
    };
    temporaryDirectories: {
        prefixes: {
            staging: string;
            image: string;
            session: string;
        };
        pattern: string;
    };
    runtime: {
        bun: {
            ramFactor: number;
            heap: {
                variable: string;
                unit: string;
            };
            environment: {
                BUN_JSC_numberOfGCMarkers: string;
                BUN_JSC_useConcurrentGC: string;
            };
        };
        node: {
            ramFactor: number;
            heap: {
                variable: string;
                prefix: string;
                unit: string;
            };
            environment: {};
        };
    };
}): number;
/** 🧽️ Drops what the child kept from the owners it finished once the managed memory it holds after a collection passed its budget (the interned rows, verified blocks, images and publications of {@link releaseInferenceMemoryV1} and every bounded cache): they only save recomputation. Answers whether it dropped, so the caller collects once more. Safe between jobs only. */
export function trimRetainedV1(budgetBytes?: number): boolean;
export function sessionEnvironmentV1(): any;
export function stagingDirectoryV1(): any;
