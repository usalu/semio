/** 🔬️ Opens the real inference driver of one wave in this process: the inference session the publisher described, under this machine's own root, one staging directory, and the claim, run and publish of an owner: claim by the digest of the record state (a stored record is never computed, a failure note of another machine gives the claim back), infer into the staging directory, publish the record to the fleet cache and remove the staged leaves. `fleetRoot` is the checkout whose facts name the cache (the root itself unless a test brings its own cache). */
export function openOwnerPoolInferenceV1({ root, fleetRoot, environment, session: bytes, globals, say }: {
    root: any;
    fleetRoot?: any;
    environment: any;
    session: any;
    globals: any;
    say?: () => void;
}): Promise<{
    revision: string;
    claim(unit: any): Promise<Readonly<{
        state: "stored";
    }> | Readonly<{
        state: "fault";
    }> | Readonly<{
        state: "refused";
    }> | Readonly<{
        state: "held";
        by: string;
    }> | {
        state: string;
        digest?: undefined;
        why?: undefined;
        code?: undefined;
        deterministic?: undefined;
        publish?: undefined;
        abandon?: undefined;
    } | {
        state: string;
        digest: string;
        why: () => string;
        code: () => string;
        deterministic: () => boolean;
        publish: () => Promise<boolean>;
        abandon: () => Promise<void>;
    }>;
    run(unit: any): Promise<boolean>;
    fail(name: any, message: any, deterministic: any): void;
    resend: (options: any) => Promise<number>;
    stats: () => Readonly<Record<"refused" | "kept" | "closures" | "offered" | "published" | "waited" | "refreshed" | "incomplete" | "diverged" | "shed" | "retried" | "leaves" | "computed" | "seeded" | "reinferred" | "resent", number> & {
        gateTimings: {
            blob: {
                started: number;
                active: number;
                milliseconds: number;
            };
            held: {
                started: number;
                active: number;
                milliseconds: number;
            };
            retry: {
                started: number;
                active: number;
                milliseconds: number;
            };
            metadata: {
                started: number;
                active: number;
                milliseconds: number;
            };
            seed: {
                started: number;
                active: number;
                milliseconds: number;
            };
            claim: {
                started: number;
                active: number;
                milliseconds: number;
            };
            peerWait: {
                started: number;
                active: number;
                milliseconds: number;
            };
        };
        refusals: Readonly<Record<string, number>>;
    }>;
    close(): void;
}>;
export function ownerPoolRevisionV1(): string;
export function ownerPoolClosureStoreV1(fleetRoot: any, policy?: {
    version: number;
    domain: string;
    pointerName: string;
    headName: string;
    sessionName: string;
    unitsName: string;
    manifestMaximumAgeMilliseconds: number;
    pointerPollMilliseconds: number;
    pointerRetryMilliseconds: number[];
    pointerBreakerWaitMaximumMilliseconds: number;
    resendFinalMilliseconds: number;
    heldRetryMilliseconds: number;
    manifestExpectedMilliseconds: number;
    manifestPollMilliseconds: number;
    manifestWaitPolls: number;
    faultRetryMilliseconds: number;
    faultRetryMaximumMilliseconds: number;
    minimumTotalMegabytes: number;
    expectedMillisecondsDefault: number;
    environmentOff: string;
    statusName: string;
    statusIntervalMilliseconds: number;
    claimTtlMilliseconds: number;
    claimExpectedMinimumMilliseconds: number;
    failureName: string;
    failureMaximumAgeMilliseconds: number;
    guardFile: string;
    guardWaitMilliseconds: number;
    guardPollMilliseconds: number;
    recycleExitCode: number;
    sweepPollMilliseconds: number;
    claimWindow: number;
    prefetchClaims: number;
    gallopRun: number;
    claimWindowMaximum: number;
    doneStoredMinimum: number;
    reopenMilliseconds: number;
    staleReopenMilliseconds: number;
    wavesRetained: number;
    wavesKept: number;
    wavesActive: number;
    childMegabytesDefault: number;
    childRecycleShareBasisPoints: number;
    childRecycleMinimumMegabytes: number;
    childRecycleMaximumMegabytes: number;
    childHardShareBasisPoints: number;
    childHardMinimumMegabytes: number;
    childLifetimeMilliseconds: number;
    maximumChildren: number;
    floorShareBasisPoints: number;
    floorMinimumMegabytes: number;
    floorMaximumMegabytes: number;
    loadCeilingBasisPointsPerCore: number;
    foregroundCoreShareBasisPoints: number;
    yieldAfterMilliseconds: number;
    swapActiveBasisPointsPerSecond: number;
    swapOutBasisPointsPerSecond: number;
    yieldKillMilliseconds: number;
    unshareableLimit: number;
    unshareablePauseMilliseconds: number;
    targetPollMilliseconds: number;
    beatMilliseconds: number;
    drainGraceMilliseconds: number;
    rateWindowMilliseconds: number;
    childEnvironment: string;
    peakSamples: number;
    peakPercentile: number;
    peakMarginPercent: number;
    recycleGrowthMegabytes: number;
    farmUnrealizedShareBasisPoints: number;
    ownHoldShareBasisPoints: number;
    drainExitMilliseconds: number;
    childRegistryDirectory: string;
    presenceDirectory: string;
    presenceMaximumAgeMilliseconds: number;
    stagingFallbackDirectory: string;
    stagingProbeMegabytes: number;
    closureStoreDirectory: string;
    closureStoreMaximumEntries: number;
    closureStoreMaximumLayers: number;
    closureStoreMaximumValues: number;
    childPriority: number;
    heavyMegabytes: number;
    noRecordRetries: number;
    minimumShareBasisPoints: number;
    announceMinimumOwners: number;
    lookaheadBuildMilliseconds: number;
    lookaheadMemoMaximum: number;
    republishShrinkBasisPoints: number;
    republishMinimumMilliseconds: number;
    republishKeepAliveMilliseconds: number;
    starvedRetryMilliseconds: number;
    leaseFileName: string;
    leaseHeartbeatMilliseconds: number;
    leaseStaleMilliseconds: number;
    leaseLostGraceMilliseconds: number;
    childMinimumAgePolls: number;
    startSpacingPolls: number;
    startingMaximum: number;
    startWarmupPolls: number;
    exitsKept: number;
    childWatchMilliseconds: number;
    orphanGraceMilliseconds: number;
    reapWaitMilliseconds: number;
}): {
    directory: string;
    limits: {
        closureStoreMaximumEntries: number;
        closureStoreMaximumLayers: number;
        closureStoreMaximumValues: number;
    };
};
export function ownerPoolSessionV1({ sent, root, shared, base }: {
    sent: any;
    root: any;
    shared: any;
    base: any;
}): any;
export function ownerPoolFleetPortV1({ root, environment, client, staging }: {
    root: any;
    environment: any;
    client: any;
    staging: any;
}): Readonly<{
    producers(): Readonly<Record<string, number>>;
    claim(info: import("../../../../../🪪️graph-state/📦️project-records/🟦️.ts").ProjectRecordInfoV1): Promise<import("../../../../../🪪️graph-state/📦️project-records/🟦️.ts").ProjectClaimV1>;
    gate(info: import("../../../../../🪪️graph-state/📦️project-records/🟦️.ts").ProjectRecordInfoV1): Promise<import("../../../../../🪪️graph-state/📦️project-records/🟦️.ts").ProjectGateV1>;
    offer(info: import("../../../../../🪪️graph-state/📦️project-records/🟦️.ts").ProjectRecordInfoV1): Promise<void>;
    resend(options?: Readonly<{
        force?: boolean;
    }>): Promise<number>;
    flush(): Promise<string>;
    stats(): Readonly<Record<"seeded" | "published" | "offered" | "waited" | "computed" | "closures" | "refused" | "reinferred" | "diverged" | "resent" | "kept" | "shed" | "refreshed" | "retried" | "leaves" | "incomplete", number> & {
        gateTimings: {
            blob: {
                started: number;
                active: number;
                milliseconds: number;
            };
            held: {
                started: number;
                active: number;
                milliseconds: number;
            };
            retry: {
                started: number;
                active: number;
                milliseconds: number;
            };
            metadata: {
                started: number;
                active: number;
                milliseconds: number;
            };
            seed: {
                started: number;
                active: number;
                milliseconds: number;
            };
            claim: {
                started: number;
                active: number;
                milliseconds: number;
            };
            peerWait: {
                started: number;
                active: number;
                milliseconds: number;
            };
        };
        refusals: Readonly<Record<string, number>>;
    }>;
}>;
