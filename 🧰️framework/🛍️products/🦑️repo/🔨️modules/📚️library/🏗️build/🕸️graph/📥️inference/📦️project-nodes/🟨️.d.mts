/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry: any): void;
/** 🧭️ Maps declared project and native roots to the same build owner. */
export function projectOwnershipRootsV1(projects: readonly { readonly name: string; readonly root: string; readonly metadata?: { readonly nativeRoot?: string } }[]): Map<string, string>;
/** 🪼️ What the reader of the owners does with an owner whose inference met a store that changed under it (a layer or inventory record added, replaced or removed by a pool child, a peer read or a landing, after the bounded looks of the lower levels): `requeue` the first time (its look starts again against the state that is there then), `aside` the second time (set aside with its reason, the read goes on and ends naming it), `undefined` for every other failure. `seen` holds the owners that were requeued.
 * @see ./🧪️tests/🔁️store-changed/🟦️.ts */
export function ownerStoreChangeV1(error: any, name: any, seen: any): "requeue" | "aside";
/** 🧾️ Says the ledger line of the owner stage every `milliseconds` for as long as the poll for the owners the fleet has not stored yet runs: the reporter of the first pass ends with that pass, so before this the line stayed at the numbers of the first minutes (`0 fetched from the fleet`, `128 of 4775 done`) for the rest of an eight-hour read while the poll went on taking records. Answers the function that stops it; nothing is told after `polling` aborted.
 * @see ./🧪️tests/🧾️poll-ledger/🟦️.ts */
export function reportWhilePollingV1({ tell, milliseconds, polling }: {
    tell: any;
    milliseconds: any;
    polling: any;
}): () => void;
/** 🧮️ Counts the owners a read set aside by reason and names the largest groups first in both languages, so a fault of the tooling that sets aside hundreds of owners shows as one group with its number, never as a line per owner only. */
export function asideCensusV1(reasons: any, top?: number): {
    en: string;
    de: string;
};
/** 🪂️ Sets one owner aside that outgrew the alone cap of a worker process: it joins the owners this machine never infers (`never`, `alone`), the cost it showed is recorded under its name (`recorder`, scaled back by `factor` so the cost table reads the measured megabytes) so the offer to the fleet and the next read know what it needs, and one line in each language says why; answers whether `error` was such an overrun, any other failure is left to the caller. @param {{ error: any, never: Set<string>, alone: Set<string>, recorder?: { record(row: object): unknown }, factor: number, say: (text: (language: string) => string) => void }} aside */
export function setAsideOverrunV1({ error, never, alone, recorder, factor, say }: {
    error: any;
    never: Set<string>;
    alone: Set<string>;
    recorder?: {
        record(row: object): unknown;
    };
    factor: number;
    say: (text: (language: string) => string) => void;
}): boolean;
/** 🛟️ Turns the failure of one owner's own inference (a catalogued refusal or a logic error; never a system error, a cancellation or a failure another layer follows) into the withheld-source failure of that owner: the named EN/DE failure is its reason (`rounds` observations, `stable` when it reproduced on settled inputs), the declaration of the owner is its source, and everything the failed inference read (the route tables included, or the rows a farm child sent with the named failure) stays among its observations, so the owner is inferred again exactly when one of them changes. A failure that is already the named failure of this owner (from a farm child or the late references) is used as it is. Answers `undefined` for every other failure.
 * @see ../../📥️load/🛟️owner-isolation/🟦️.ts */
export function ownerFailureAsWithheldV1(raised: any, { workspaceRoot, root, name, aborted, rounds, stable }: {
    workspaceRoot: any;
    root: any;
    name: any;
    aborted: any;
    rounds?: number;
    stable?: boolean;
}): Error & {
    observedRows?: any[];
    code: string;
    source: string;
    sha256: string;
};
/** 🧭️ The decision of the shared table (see `ownerFailureDecisionV1`) for one failure of an owner inferred in this process: the rows it consumed up to the failure are taken from the failure and verified outside the validation round of the inference, so a file that moved after it was read is seen as moved. */
export function ownerRetryPlanOfV1(raised: any, { aborted, round, started, scopeRows, hold, now }: {
    aborted: any;
    round: any;
    started: any;
    scopeRows?: boolean;
    hold?: (rows: any) => Promise<boolean>;
    now: any;
}): Promise<{
    rows: any[];
    decision: import("../../📥️load/🛟️owner-isolation/🟦️.ts").OwnerDecisionV1;
    milliseconds: number;
}>;
/** 🛟️ What the inference of one owner makes of its failure, inside its observation: its own source failure, else (by the shared decision table) a retry (the failure that makes {@link observeOwnerAttemptsV1} observe the owner again after the pause), or the withheld-source failure with the named EN/DE failure of the owner, or `undefined` when the failure is another layer's; a caller that never retries passes the last round.
 * @see ../../📥️load/🛟️owner-isolation/🟦️.ts */
export function ownerInferenceFailureV1(raised: any, { workspaceRoot, root, name, aborted, round, started }: {
    workspaceRoot: any;
    root: any;
    name: any;
    aborted: any;
    round: any;
    started: any;
}): Promise<(Error & {
    observedRows?: any[];
    code: string;
    source: string;
    sha256: string;
}) | (Error & {
    code: "BUILD_SOURCE_UNPARSEABLE";
    source: string;
    sha256: string;
})>;
/** 🔁️ Runs the observation of one owner again while its failure said the inputs moved: `run(round)` throws {@link OWNER_RETRY_CODE_V1} with the pause to wait (and the bilingual line `[graph-owner-retry]` says why); any other outcome is the outcome. The rounds are bounded by the table, which never asks for a retry in the last one.
 * @see ../../📥️load/🛟️owner-isolation/🧪️tests/🟦️.ts */
export function observeOwnerAttemptsV1(run: any, { pause, say }?: {
    pause?: (milliseconds: any) => Promise<any>;
    say?: (line: any) => boolean;
}): Promise<any>;
/** 🔁️ Resolves the closure references of one owner with the same isolation: a failure that is the owner's own is observed again while the rows it consumed (`rows()`, with what the failure carries) moved, and a failure that reproduces on settled inputs (or kept moving) is thrown as the named failure of the owner with those rows; source failures and failures another layer follows pass through unchanged for their own handling.
 * @param {() => Promise<unknown>} body @param {{ owner: string, scope: { workspaceRoot: string, fallback: string }, aborted?: () => boolean, rows?: () => readonly unknown[], pause?: (milliseconds: number) => Promise<void>, say?: (line: string) => void, hold?: (rows: readonly unknown[]) => Promise<boolean> }} port */
export function observeRefsWithRetriesV1(body: () => Promise<unknown>, { owner, scope, aborted, rows, pause, say, hold }: {
    owner: string;
    scope: {
        workspaceRoot: string;
        fallback: string;
    };
    aborted?: () => boolean;
    rows?: () => readonly unknown[];
    pause?: (milliseconds: number) => Promise<void>;
    say?: (line: string) => void;
    hold?: (rows: readonly unknown[]) => Promise<boolean>;
}): Promise<unknown>;
/** 🛟️ The failure of one owner's closure references as a fact about that owner: the named failure of this owner (see {@link observeRefsWithRetriesV1}, or a farm child's answer), its own source (see `ownerSourceFailureV1`), else the named failure of its inference as `ownerFailureAsWithheldV1` withholds it; the failures another layer follows (a farm job that failed, a deferred owner, a store that changed) answer `undefined`. */
export function ownerRefsFailureV1(raised: any, scope: any): (Error & {
    observedRows?: any[];
    code: string;
    source: string;
    sha256: string;
}) | (Error & {
    code: "BUILD_SOURCE_UNPARSEABLE";
    source: string;
    sha256: string;
});
/** 📛️ Names the project a failing inference belongs to without replacing the error, so a repeated settlement round says which project stops the build. */
export function tagProjectFailureV1(root: any, run: any): Promise<any>;
/** 🧵️ Bounds concurrently inferred projects; one worker is the serial reference order. */
export function projectConcurrencyV1(options: any, environment?: NodeJS.ProcessEnv): number;
/** 🛣️ The projects inferred at once by one read: `explicit` when the caller names it, else the cores (at most eight), the memory the parent may grow by divided by what one owner is measured to hold (`parentMegabytes` / `ownerMegabytes`), and never fewer than the cut of the load allows (`cut`, Infinity when uncut): the cut ladder halves the lanes after a plan overrun, but the governor admits every owner by its measured footprint, so a cut load keeps the lanes its memory fits (the worker that read with 1 lane held 1.3 to 3.4 GB of a 6.5 GB plan).
 * @param {{ cores: number, cut: number, parentMegabytes: number, ownerMegabytes: number, explicit?: number }} lanes
 * @see ./🧪️tests/🛣️lanes/🟦️.ts */
export function inferenceLanesV1({ cores, cut, parentMegabytes, ownerMegabytes, explicit }: {
    cores: number;
    cut: number;
    parentMegabytes: number;
    ownerMegabytes: number;
    explicit?: number;
}): number;
/** 🪨️ Reports and cancels inference settlement rounds through the original invocation. */
export function settlementOptionsV1(context: any): {
    signal: any;
    onRound: (round: any) => Promise<void>;
};
/** 📜️ The generator contracts of the workspace taxonomy, read through the observed source analysis in the scope of the caller: a graph construction reads them once and keys every project record with their digest. */
export function projectGeneratorContractsV1(workspaceRoot: any): any;
/** 🧱️ Builds, from plain data, what the inference of one project shares across the projects of a graph construction; a worker process opens the session its parent describes, the generator contracts included: they are no fact of a project record but part of its key, so a worker that read them again after a peer edit would write content of other contracts under the key of its parent. */
export function createProjectInferenceEnvironmentV1(session: any): {
    workspaceRoot: any;
    contracts: any;
    commandInputs: any;
    scripts: any;
    projectsByRoot: Map<any, any>;
    componentRoots: any;
    nativeCache: Map<any, any>;
    nativeClosures: Map<any, any>;
    context: {
        cargoReceiptArchive?: string;
        workspaceRoot: any;
        registry: any;
        lateClosures: boolean;
    };
    registryAskedFor: any;
};
/** 🔄️ Gives the environment of a long-lived worker the registry its next job was asked under: the worker keeps its registry while the digest its parent names is the one it holds and reads the current registry of the checkout otherwise, so a registry edit costs no worker (the rows a record carries are what decides which records the edit moves). */
export function adoptProjectInferenceRegistryV1(environment: any, digest: any): void;
/** 🗄️ Makes this process use the source analyses of the dataset (`analysisStore`, a directory) unless `SEMIO_ANALYSIS_STORE` is `off`; none without a directory. */
export function useAnalysisStoreV1(workspaceRoot: any, analysisStore: any, environment?: NodeJS.ProcessEnv): void;
export function useGeneratorContractsV1(workspaceRoot: any, contracts: any): void;
/** 🌐️ Infers the node of one project: its defaults, its native or release preparation and its build modes; a source that does not parse withholds the project instead of failing the graph. What the inference reads of the generator contracts is recorded as one `global` row of the record, so the record key holds the owner's inputs only.
 * @see ../📜️contract-reads/🟨️.mjs */
export function inferProjectBodyV1(environment: any, job: any, admission: any): Promise<any>;
/** ✍️ Writes the persisted record of one project into the graph directories the running body is staged to, under the key and the observation scope the parent uses, so the parent finds it valid once it adopted the leaves. What the job leaves in the cache shared by the owners of this child (the module graph, the closure walks, the source reads) is released once it grew by `lookReleaseGrowthBytes` beyond its lowest reading, like after a look or a warm job: the child serves many owners one after the other and kept the state of every one of them until its memory made the pool recycle it, so a heavy owner then landed on top of everything the earlier ones left. The project is inferred inside one closure pass, as the parent does for the whole of its discovery: a shared closure entry is verified once for the project, so a peer that changes a provider file while the project is inferred cannot make the entry hold when it is admitted and not hold when it is expanded (`closure.provider-entry-stale` of a worker); the parent verifies the record it adopts. */
export function produceProjectRecordV1(environment: any, job: any): Promise<void>;
/** 🔱️ Settles one owner for the warm pass in a farm child: reads its stored record from the real graph store (the staging directory of a child holds nothing of the parent's), brings the closure entries it names up to date inside one closure pass (the stale ones are derived here, in the child's capped process, and saved to the closure store, which this child binds writable) and appends one durable row. The reply carries a tiny `weight`, so a child that serves hundreds of such jobs is recycled by its memory and not as if each were a derivation, and `peakMegabytes`, the memory this process grew by.
 * @see ./🔱️warm/🟨️.mjs */
export function warmProjectRecordV1(environment: any, job: any): Promise<{
    names: any[];
    outcome: any;
    cpuMilliseconds: any;
    peakMegabytes: number;
    weight: number;
}>;
/** 🔭️ Looks at the owners of one batch in a farm child, the only place a look runs while a farm exists: for each owner the child derives what the parent used to derive (native or release preparation, the assembly authority, the head of the record key) from the global parts the parent sent, verifies the stored record and resolves the closure references, and answers per owner `{ name, native, pipeline, head, verdict, headerDigest, refs }`; an owner it could not look at is answered `{ name, failed }` and does not fail the others of its batch. The reply carries a small `weight` per owner.
 * @see ./🔭️look-queue/🧪️tests/🟦️.ts */
export function lookOwnersV1(environment: any, job: any): Promise<{
    names: any[];
    looks: any[];
    cpuMilliseconds: number;
    peakMegabytes: number;
    weight: number;
}>;
/** 🤝️ Verifies one stored owner record in a farm child, the only verification it gets in a take: the child reads the record plainly from the real graph store, settles its closure entries (the stale ones are derived here and saved to the closure store, which this child binds writable) and verifies every observed row, then answers the verdict of `verifyStoredProjectRecordV1` (`holds`, `stale`, `other`, `missing`) with the digest of the record header it judged, so the reader that asked adopts the record without settling, verifying or probing anything itself. The reply carries a tiny `weight` like a warm job.
 * @see ../../../👁️observation/🧪️tests/🤝️adopted-verdict */
export function observeProjectRecordV1(environment: any, job: any): Promise<any>;
/** 🪘️ What a farm child answers instead of a reference when it could not resolve the closure references of an owner: a source that does not parse (the parent withholds the owner from it) or any other failure (named, the parent asks again). */
export function recordHeaderDigestV1(cachePath: any): string;
/** 🪘️ What a farm child answers instead of a reference (second form). */
export function refsFailureV1(raised: any, scope?: any): {
    ownerFailed: import("../../📥️load/🛟️owner-isolation/🟦️.ts").OwnerFailureReplyV1;
    unparseable?: undefined;
    failed?: undefined;
} | {
    unparseable: {
        unresolvedImport?: boolean;
        replicaUnsettled?: boolean;
        vanishedPath?: any;
        source: string;
        sha256: string;
        message: string;
    };
    ownerFailed?: undefined;
    failed?: undefined;
} | {
    failed: string;
    ownerFailed?: undefined;
    unparseable?: undefined;
};
/** 🪘️ Asks farm children for the closure references of one owner until one answers a reference or a withheld source, up to `attempts` times; undefined when no farm exists any more (the parent then resolves them, as it always did without a farm), a refusal naming the owner and the last failure when every try failed. @param {{ farm: { observe: (job: object) => Promise<object | undefined>, exists: () => boolean }, job: object, headerDigest: string, attempts?: number }} options */
export function askOwnerRefsV1({ farm, job, headerDigest, attempts }: {
    farm: {
        observe: (job: object) => Promise<object | undefined>;
        exists: () => boolean;
    };
    job: object;
    headerDigest: string;
    attempts?: number;
}): Promise<{
    refs: any;
    headerDigest: string;
}>;
/** 🪘️ Resolves the closure references of the stored record whose header digest is `headerDigest` in this process (a farm child that just verified it) and files the resolved project and the plan of its rows in the verdict directory of the read; answers the reference the parent keeps (path, digest of the file, size, header digest, the process that resolved it) or undefined when the record changed, is withheld, has a layer that is not stored or there is no read directory. The parent streams the file only when it assembles the owner.
 * @see ../🧪️tests/🪘️refs-file */
export function resolveOwnerRefsV1(environment: any, job: any, headerDigest: any): Promise<{
    path: string;
    digest: string;
    size: number;
    headerDigest: string;
    resolver: number;
}>;
/** 🪘️ The resolved result a farm child filed for the record the parent adopted, as the closure resolution of the parent would have answered it: the project and rows and derived facts listed in `log` from the closure store. Undefined (the parent then resolves itself) when the file is gone, torn or not the one the reference names, when the record it was made from is not the one the parent holds, or when a layer of the store is lost; the file is removed once read.
 * @see ../🧪️tests/🪘️refs-file */
export function adoptOwnerRefsV1(refs: any, headerDigest: any, workspaceRoot: any, scripts: any, log: any): {
    project: any;
    rows: any;
    derived: any;
    resolver: any;
};
/** 🧷️ What an owner admission selects of one project: the selected targets (`undefined` when the admission names none for it), the sorted selected inputs and the project JSON reduced to the selected targets. The one function the reading machine and a pool child share, so both file the record under the same key.
 * @see ./🧪️tests/🤝️pool-admission/🟦️.ts */
export function ownerAdmissionSelectionV1(admission: any, json: any): {
    selectedTargets: any;
    selectedInputs: any[];
    activeJson: any;
};
/** 🏭️ Applies the generated task prerequisites an admission found to the authored project; a consumer the Print catalogue synthesizes is left to project assembly, which replaces it and derives the same producers from its command closure, and any other absent consumer is still refused.
 * @see ../🧩️component-targets/🟨️.mjs
 * @see ../🧱️project-assembly/🟨️.mjs */
export function withOwnerGeneratedDependenciesV1(json: any, generated: any, workspaceRoot: any): any;
/** 🏷️ The job of one owner of a wave that is inferred without an admission selection, from its project JSON and the head parts the wave shares: the same fields the wave computes for the owner it infers itself (native or release preparation, the assembly authority, the head of the record key and the record file name), so a machine that pulls the owner from the fleet pool files its record under the key the machine that runs the wave looks up. `environment` is the one of {@link createProjectInferenceEnvironmentV1}.
 * @param {any} environment
 * @param {any} globals
 * @param {{ name: string, json: object, admission?: any }} owner */
export function ownerJobV1(environment: any, globals: any, { name, json: raw, admission }: {
    name: string;
    json: object;
    admission?: any;
}): {
    admission?: boolean;
    name: string;
    root: any;
    json: any;
    native: boolean;
    pipeline: boolean;
    nativeRoot: any;
    selectedTargets: any;
    selectedInputs: any[];
    head: string[];
    cacheKey: string;
};
/** 🔁️ Opens the answer of derived facts for a generation: the same inference environment as a build, so asking a command walk again reads the live files exactly as the inference that recorded it did; every question runs in its own observation snapshot. */
export function openGenerationDeriverV1({ workspaceRoot, registry }: {
    workspaceRoot: any;
    registry: any;
}): Promise<{
    (row: any, signal: any, pass: any): any;
    readonly scripts: any;
}>;
/** 🧺️ Runs the whole-workspace setup of an inference once per share: a later call of the same command (the build after the prefetch) reuses it while every observation it was made from still holds, replays those observations into its own capture, and counts `computed` and `reused` on the share. */
export function sharedSetupV1(share: any, key: any, compute: any, checkpoint: any): Promise<any>;
/** ⏲️ The farm with its wait charged to the owner clock under `farm` (the same farm when there is none). */
export function timedFarmV1(farm: any, clock: any): any;
/** 🛑️ The refusal of an owner job that no farm child could do: the owner is set aside with this reason and the read goes on (see `setAside`). */
export function farmJobRefusedV1(name: any, root: any, what: any): Error & {
    code: string;
    semioProject: any;
};
/** 🧭️ Runs the farm preparation of one owner through `away` and names each wait of it for the progress line, in both languages: first the farm child (or its start), then the memory governor that lets the owner back into the process, then the process itself. */
export function stagedPrepareV1(name: any, away: any, work: any): Promise<any>;
/** 🅿️ The owners of a wave that have run for `PARKED_SECONDS_V1` with no observation row, or with no new row for that long (a project of thousands of rows that waits an hour for the memory governor is as parked as one with none), and why: the stage they are in (a farm child, the memory governor, the closure derivation of the parent, the recording of rows), one bilingual line per owner at most every `PARKED_REPEAT_SECONDS_V1`. `say` writes a line; `told` remembers when a name was last named. */
export function reportParkedOwnersV1(list: any, told: any, say: any, now?: number, detail?: any): void;
/** 🧭️ The order owners start in: the owners the cost table says need a solo grant (`alone`) last, before them the ones recorded as slow (`slow`), the held requests first (`rank`) within each class, then the owners whose stored record is present (`present`, names) before those without one, so the cheap ones finish and publish first; the order inside a class is kept.
 * @param {any[]} jobs
 * @param {{ alone?: Set<string>, slow?: Set<string>, rank?: (name: string) => number, present?: Set<string> }} [order] */
export function orderOwnerJobsV1(jobs: any[], { alone, slow, rank, present }?: {
    alone?: Set<string>;
    slow?: Set<string>;
    rank?: (name: string) => number;
    present?: Set<string>;
}): any[];
/** 🏠️ The cost table with only the samples that this machine or a smaller one measured: what a bigger host measured (a lax heap that shares its warm-up) informs an owner nobody here ran, but it is no evidence that the owner does not fit this machine, so it never bars an owner here; a stop that this machine records after a real overrun is its own evidence.
 * @see ./🧪️tests/🌍️bigger-host/🟦️.ts */
export function ownHostTableV1(table: any, hostMegabytes: any): any;
/** 🔁️ The owners a read that waited for the fleet in vain runs here once, alone, before it refuses: all the owners it waited for the first time, none the second time. A pure function.
 * @see ./🧪️tests/🔁️retry-alone/🟦️.ts */
export function heavyRetryNamesV1(left: any, retried: any): any[];
/** ⏱️ What counts as progress while the read waits for the fleet to infer `names`: the owners among them that arrived, nothing else. The producers a machine has heard from (a new machine delivering ANY record) are no progress of these owners; counting them restarted the stall clock of the wait at every new machine, so one heavy owner kept a worker waiting for hours. A pure function.
 * @see ./🧪️tests/⏱️heavy-bound/🟦️.ts */
export function heavyProgressSignV1(names: any, taken: any): any;
/** 🧱️ The most one owner may take while it runs alone on a machine that has a plan limit: the solo grant, but never more than the share `planShareBasisPoints` of what the plan guard allows the whole plan, and never less than the grant of an owner beside others, so the owner's own limit always stops it before the plan guard blames the plan. An unlimited plan leaves the solo grant. */
export function hereLimitBytesV1({ limitBytes, soloBytes, planBytes, planShareBasisPoints, aloneBytes }: {
    limitBytes: any;
    soloBytes: any;
    planBytes: any;
    planShareBasisPoints?: number;
    aloneBytes?: number;
}): number;
/** 🏔️ The managed bytes one owner may always take while it runs alone, derived from the HOST and never from the memory that happens to be free: what the farm lets a solo child reach (`farmAloneCapV1` of the host, a physical footprint) in managed bytes, never more than the grant the host's own memory gives one owner (`hostSoloBytes`). The momentary availability only raises the limit above this floor, so an owner is never stopped at a number that a busy moment of a 16 GB machine made smaller than the cap its own child process runs under (m06 2026-11-27: limit 4096 MB, child alone cap 4200 MB). A pure function. */
export function aloneFloorBytesV1({ hostMegabytes, hostSoloBytes, factor }: {
    hostMegabytes: any;
    hostSoloBytes: any;
    factor: any;
}): number;
/** 📏️ The peak a farm child reports (its physical footprint in bytes) in the unit of the cost table, the managed bytes: divided by the footprint factor, so `known` multiplies it back to the footprint once and not twice; undefined stays undefined, no factor leaves the bytes. */
export function ownerMeasuredManagedBytesV1(bytes: any, factor: any): any;
/** 🪙️ What one project may take on this machine and where the cost of every owner is recorded: the limit is the grant of the machine for one project (`ownerGrantV1` of half its memory, never below the growth budget of the parent), none on a serving machine or with `SEMIO_GRAPH_OWNER_LIMIT=off`; a cost module that cannot be loaded enforces nothing and records nothing (a read never depends on it). A limited machine can read alone: `heavy(names)` names the owners whose recorded cost does not fit that grant, which the inference runs one at a time after the others, and `soloLimitBytes()` is the grant of one owner while nothing else runs (`soloGrantV1` of the memory available at that moment, never below the limit), taken when the solo owner starts. @param {any} workspaceRoot
 * @param {any} environment
 * @param {number} budgetBytes
 * @param {any} [rowsOf]
 * @param {(() => number | undefined)} [availableBytes] the available memory of the host in bytes
 * @param {() => number} [hostMegabytes] */
export function graphOwnerEnforcementV1(workspaceRoot: any, environment: any, budgetBytes: number, rowsOf?: any, availableBytes?: (() => number | undefined), hostMegabytes?: () => number): Promise<{
    cost?: undefined;
    recorder?: undefined;
    limitBytes?: undefined;
    slow?: undefined;
    recordedBytes?: undefined;
    stopped?: undefined;
    known?: undefined;
    neverHere?: undefined;
    heavy?: undefined;
    soloLimitBytes?: undefined;
} | {
    cost: typeof import("../../../🪪️graph-state/🙋️wanted/💰️cost/🟦️.ts");
    recorder: Readonly<{
        record(row: Readonly<{
            key: string;
            kind: string;
            takenBytes: number;
            seconds: number;
            stopped: boolean;
        }>): void;
        flush(): void;
        table(): import("../../../🪪️graph-state/🙋️wanted/💰️cost/🟦️.ts").OwnerCostTableV1;
    }>;
    limitBytes: any;
    slow: (names: any) => any;
    recordedBytes?: undefined;
    stopped?: undefined;
    known?: undefined;
    neverHere?: undefined;
    heavy?: undefined;
    soloLimitBytes?: undefined;
} | {
    cost: typeof import("../../../🪪️graph-state/🙋️wanted/💰️cost/🟦️.ts");
    recorder: Readonly<{
        record(row: Readonly<{
            key: string;
            kind: string;
            takenBytes: number;
            seconds: number;
            stopped: boolean;
        }>): void;
        flush(): void;
        table(): import("../../../🪪️graph-state/🙋️wanted/💰️cost/🟦️.ts").OwnerCostTableV1;
    }>;
    limitBytes: number;
    slow: (names: any) => any;
    recordedBytes: (name: any) => number;
    stopped: (name: any) => number;
    known: (name: any) => number;
    neverHere: (names: any, childFootprintMegabytes?: any) => any;
    heavy: (names: any) => string[];
    soloLimitBytes: () => number;
}>;
/** 🧾️ The project configuration candidates of a read: the listed files and the sibling `📋️project.json` of every listed Cargo manifest, in an admission read as in any other, so the owner of a manifest is declared at its root and no project is built under the package name there.
 * @see ./🧪️tests/🦀️cargo-stand-in/🟦️.ts */
export function projectConfigCandidatesV1(configFiles: any, workspaceRoot: any): any;
/** 🛡️ Infers the project nodes of every authored emoji-named project config. Nx's native walker sometimes hands back lossy paths with U+FFFD where a multi-byte emoji used to be: those are unopenable duplicates of a real file and are skipped. */
export function emojiProjectJsonNodes(configFiles: any, options: any, context: any): Promise<unknown>;
/** 🏷️ Names this component as its roster entry does. */
export const component: "project-nodes";
/** 🧊️ The first moment from which a recorded STOP of an owner in a farm child is its own: before it an alone job could land on a child that kept the memory of earlier jobs, so such a stop proves nothing about the owner and never refuses it (2026-11-18 00:30 UTC, `graph.farm-overrun` now runs alone only in a fresh child). */
export const STOPS_ATTRIBUTABLE_FROM_MS_V1: 1794961800000;
export function ownerFailureIsForeignV1(raised: any, aborted: any): boolean;
/** 🔁️ The code of the failure an owner inference throws when its failure was on inputs that moved (or were written within the racy window): the attempt loop {@link observeOwnerAttemptsV1} observes the owner again after the pause it names. */
export const OWNER_RETRY_CODE_V1: "BUILD_OWNER_RETRY";
export function analysisStoreDirectoryOfV1(closureStore: any): string;
export function projectRecordReusableV1(value: any): boolean;
export function projectRecordKeyV1(head: any, root: any, json: any, selectedTargets: any, selectedInputs: any): any[];
export function ownerRecordKeyTextV1(key: any): string;
/** ⏳️ How long a reader waits for the verdict of a farm child before it verifies the record itself: a child that derives stale closure entries or is lost must never hold a take lane for ever. */
export const OWNER_VERDICT_WAIT_MILLISECONDS_V1: 180000;
export function verdictWithinV1(work: any, milliseconds: any): Promise<any>;
export namespace ownerRefsCountsV1 {
    let adopted: number;
    let resolved: number;
}
export function ownerRefsFileV1(directory: any, headerDigest: any): string;
export function ownerAdmissionCompilesV1(activeJson: any, selectedInputs: any, nativeCandidate: any, nativeTargets: any): boolean;
export function ownerAdmissionOfV1(admission: any, job: any): {
    generated?: any;
    inputs: any[];
    targets?: any;
};
/** 🐌️ The recorded seconds from which an owner counts as slow: it runs after the owners that take seconds, so the minutes of its synchronous stretches never hold back the light owners and their workers. */
export const OWNER_SLOW_SECONDS_V1: 120;

/** 🎯️ Selects admitted playground targets; undefined preserves full-graph validation. */
export function playgroundPreparationSelectionV1(admission: {targets: Readonly<Record<string, readonly string[]>>} | undefined, name: string): readonly string[] | undefined;
