/** 🥾️ Declares the boot program of the replica daemon for its TypeScript consumers; the boot program itself stays a plain script that is installed outside every worktree. */
export const bootVersionV1: number;
/** 🧭️ Where the module lives below the repository root. */
export const moduleRelativeV1: string;
/** ⏱️ The limits of the boot loop in milliseconds. */
export interface EntryLimitsV1 { readonly earlyMs: number; readonly readyMs: number; readonly silentMs: number; readonly killMs: number; readonly graceMs: number; readonly pollMs: number; readonly backoffMs: number; readonly backoffMaxMs: number; readonly storeMs: number; readonly refuseMs: number; readonly gateMs: number; readonly gateRetryMs: number; readonly channelIntervalMs: number; readonly channelBackoffMs: number; readonly channelBackoffMaxMs: number; readonly channelInstallMs: number; readonly takeoverDwellMs: number; readonly takeoverQuietMs: number; readonly rebaselineHoldMaxMs: number; readonly promotionDwellMs: number; }
/** 🥾️ What one boot loop needs: the installed entry directory, the worktree, the module path below it, the store root, the environment of the daemon, the limits, the daemon arguments and the log sink. */
export interface BootContextV1 { readonly entry: string; readonly worktree: string; readonly moduleRel: string; readonly storeRoot: () => string | undefined; readonly environment: Readonly<Record<string, string | undefined>>; readonly limits: EntryLimitsV1; readonly args: readonly string[]; readonly say: (line: string) => unknown; /** ⏳️ The wait between two starts (milliseconds, abort signal); the boot loop sleeps by default, a test passes a recorder. */ readonly pause?: (milliseconds: number, signal: AbortSignal) => Promise<void>; }
/** 📂️ The per-account directory of the installed boot program. */
export function entryDirectoryV1(env?: Readonly<Record<string, string | undefined>>, platform?: string, home?: string): string;
/** ⏱️ The limits in milliseconds, each overridable by `SEMIO_FLEET_ENTRY_<NAME>`. */
export function limitsV1(env?: Readonly<Record<string, string | undefined>>): EntryLimitsV1;
/** 🥾️ The boot loop: it resolves to the exit code of the boot program once it is stopped. */
export function runBootV1(context: BootContextV1, signal: AbortSignal): Promise<number>;
/** 🧪️ Proves the boot program on throwaway directories; resolves to `undefined` when it holds, else to the reason. `scale` stretches every limit (defaults to `selfTestScaleV1()`). */
export function selfTestV1(options?: Readonly<{ scale?: number }>): Promise<string | undefined>;
/** 🧪️ The factor that stretches the limits of the self-test under load: the load average per core, rounded up, within 1 and 10. */
export function selfTestScaleV1(load?: number, cores?: number, environment?: Readonly<Record<string, string | undefined>>): number;
/** 🔎️ One order file of the supervisor as the boot stage reads it. */
export interface DirectiveV1 { readonly version: 1; readonly originId: string; readonly by: string; readonly sequence: number; readonly wallMs: number; readonly reason: string; readonly drainMs?: number; }
/** 🔎️ The verdict on the content of an order file: `idle`, `due` or `refused` (`shape` or `origin`). */
export type DirectiveVerdictV1 = Readonly<{ kind: "idle" }> | Readonly<{ kind: "due"; directive: DirectiveV1 }> | Readonly<{ kind: "refused"; why: "shape" | "origin" }>;
/** 🧭️ One step of a code source plan: a sealed snapshot of this machine or a generation of the store. */
export type CodeSourceStepV1 = Readonly<{ source: "snapshot" | "store"; digest: string }>;
/** 🧭️ The order in which the boot stage tries code once the worktree code fails its self-check (twin of the supervisor's `codeSourcePlanV1`): green store generations sealed after the newest local snapshot first, then the local snapshots, then every other offer. */
export function codeSourcePlanV1(locals: readonly Readonly<{ digest: string; createdMs: number }>[], offers: readonly Readonly<{ digest: string; createdMs: number; healthy: number; pinned: boolean }>[]): CodeSourceStepV1[];
/** 🔎️ The verdict on the content of an order file for the boot stage (twin of the supervisor's `directiveVerdictV1`). */
export function directiveVerdictV1(value: unknown, originId: string, handled: number): DirectiveVerdictV1;

/** 💀️ The policy of the dead recovery (`DeadRecovery` of the entry schema). */
export const deadRecoveryPolicyV1: Readonly<{graceMilliseconds: number; legacyDeadlineMilliseconds: number; sealedRunFile: string; recordFile: string}>;

/** 💀️ Whether an upgrade record is a dead recovery: `abandon` or `keep` (twin of `dead_recovery_verdict`). */
export function deadRecoveryVerdictV1(record: unknown, nowMs: number, nativeSealedRun: boolean): "keep" | "abandon";

/** 💀️ Ends a recovery that no daemon can finish and removes the sealed-run request of a native start; returns the verdict, never throws. */
export function settleDeadRecoveryV1(root: string, store: string | undefined, native: boolean, nowMs?: number): "keep" | "abandon";
/** 🗣️ The bilingual words of one outcome of an order. */
export function directedMessageV1(state: "stopping" | "restarted" | "refused", sequence: number, by: string, why?: string): Readonly<{ en: string; de: string }>;
/** 🔄️ Whether the installed boot program is newer than the one this process runs and intact. */
export function bootRefreshDueV1(entry: string, running?: string, runningVersion?: number, runningFile?: string): boolean;
/** 🧯️ Imports `file` in a child process and answers why it failed, `undefined` when every import resolves. */
export function dryImportV1(file: string, options?: Readonly<{ timeoutMs?: number; runtime?: string }>): Promise<string | undefined>;
/** 📌️ Keeps the closure of `script` as the last good code when it is the closure read at the start; answers its digest or `undefined`. */
export function keepLastGoodV1(entry: string, root: string, moduleRel: string, script: string, startedDigest: string, now?: number): string | undefined;
/** 🔍️ Checks the installed files against `entry.json`: the list of problems, empty when the installation is intact. */
export function verifyV1(entry: string): string[];
/** 📥️ The outcome of one installation. */
export interface InstallResultV1 { readonly action: string; readonly version: number; readonly reason?: string; readonly installed?: number; readonly changed?: boolean; }
/** 📥️ Installs the boot program of this directory into `entry`. */
export function installV1(options: Readonly<{ entry: string; worktree: string; store?: string | null; moduleRel?: string; takeOver?: boolean; from?: string; now?: number; program?: Buffer; selfTest?: () => Promise<string | undefined> }>): Promise<InstallResultV1>;
/** 🦀️ The native daemon command of this machine (`engine` file: `script`, `rust`, else `auto` behind the health gate), `undefined` when the script daemon runs. */
export function nativeEngineV1(entry: string, root: string, environment?: Readonly<Record<string, string | undefined>>): { readonly command: string; readonly args: readonly string[] } | undefined;
/** 🚚️ The outcome of staging a native binary: `staged` (replaced), `current` (identical) or `refused` (self-check or copy failed, the installed binary stays). */
export interface StageNativeResultV1 { readonly action: "current" | "staged" | "refused"; readonly digest: string | null; readonly sourceDigest?: string | null; readonly reason?: string; }
/** 🚚️ Stages a binary as the native daemon of `entry` by a fresh file and a rename after its self-check; the digest file names the digest of the native sources the binary reports (else the one of its record, else the sha256 of its bytes). `expect` is the record of a publication the bytes and the reported sources must match. */
export function stageNativeV1(entry: string, file: string, environment: Readonly<Record<string, string | undefined>>, limits: EntryLimitsV1, say?: (line: string) => void, expect?: Readonly<{ sha256?: string; sourceDigest?: string | null }>): Promise<StageNativeResultV1>;
/** 🧭️ The publication target of this machine (`<os>-<arch>`). */
export function targetV1(): string;
/** 📤️ Where an install publishes the native binary of a platform for the fleet and how often a worker looks. */
export const nativePublicationV1: Readonly<{ directory: readonly string[]; record: string; keep: number; maximumRecordBytes: number; maximumRecords: number; maximumAgeMilliseconds: number; timeDigits: number; upgradeEveryMilliseconds: number; upgradeAfterMilliseconds: number; promotion: Readonly<{ file: string; maximumBytes: number; proofPrefix: string }>; takeoverDwellMilliseconds: number; takeoverQuietMilliseconds: number; rebaselineHoldMaximumMilliseconds: number; promotionDwellMilliseconds: number; bootstrap: Readonly<{ directory: readonly string[]; seal: string; files: string; moduleRoot: string }>; release: Readonly<{ file: string; receipt: string; dispatcher: string; dispatcherWindows: string; inputs: string; maximumReceiptBytes: number; maximumInputsBytes: number }>; withdrawal: Readonly<{ file: string; maximumBytes: number; maximumReasonCharacters: number }> }>;
/** 🗣️ The texts of the verb `withdraw` in both languages (`WithdrawalText` of the native schema). */
export const nativeWithdrawalTextV1: Readonly<Record<"withdrawn" | "already" | "missing" | "reason" | "refusedPromotion", Readonly<{ en: string; de: string }>>>;
/** 📎️ The sha256 of the release members a record holds beside its binary (`RecordRelease` of the native schema). */
export interface NativeRecordReleaseV1 { readonly receipt: string; readonly dispatcher: string | null; readonly inputs: string; }
/** 🧾️ One published native binary (`Record` of the native schema) and the directory that holds it. */
export interface NativeRecordV1 { readonly version: 1; readonly target: string; readonly sha256: string; readonly bytes: number; readonly sourceDigest: string | null; readonly generation: string | null; readonly publishedAtMs: number; readonly publisher: string; readonly release?: NativeRecordReleaseV1 | null; readonly directory?: string; readonly promoted?: boolean; readonly withdrawn?: string | null; }
/** 🚮️ Whether `marker` withdraws `record` (`Withdrawal` of the native schema). */
export function nativeWithdrawalHoldsV1(record: Readonly<{ target: string; sha256: string }>, marker: unknown): boolean;
/** ✂️ The records a publication keeps: the newest `keep` and the newest promoted record that is not withdrawn, newest first (`Prune` of the native schema). */
export function nativeKeptV1<T extends Readonly<{ sha256: string; publishedAtMs: number; promoted?: boolean; withdrawn?: string | null | boolean }>>(rows: readonly T[], keep?: number): T[];
/** 🚮️ Withdraws the published native binary `sha256` of `target` with a reason and who withdraws; throws in both languages for a missing reason or record. */
export function withdrawNativeV1(store: string, options: Readonly<{ target?: string; sha256: string; reason: string; by: string; nowMs?: number }>): { readonly withdrawn: boolean; readonly already: boolean; readonly target: string; readonly sha256: string };
/** 🔧️ What is known of the installed native binary: its sha256 and modification time and the digest of the sources it was built from. */
export interface NativeInstalledV1 { readonly sha256: string | null; readonly mtimeMs: number | null; readonly sourceDigest: string | null; }
/** 🕰️ The reasons of a native takeover hold, as the `HoldReason` enum of the native schema lists them (checked against it by the native tests). */
export type NativeHoldReasonV1 = "rebaseline" | "dwell" | "quiet";

/** 🕰️ Why a native takeover still waits, or null when it may proceed: a rebaseline younger than its maximum (`rebaselineAgeMs`, null without one in force), the dwell after start, or the quiet time after the newest publication. */
export function nativeUpgradeHoldV1(input: Readonly<{ uptimeMs: number; topPublishedAtMs: number; rebaselineAgeMs: number | null; nowMs: number }>, policy?: Readonly<{ takeoverDwellMilliseconds: number; takeoverQuietMilliseconds: number; rebaselineHoldMaximumMilliseconds: number }>): NativeHoldReasonV1 | null;

/** 🔎️ How long the worktree is in a receive-only rebaseline that is not yet resynced (milliseconds since its marker), null when none is in force. */
export function rebaselineAgeV1(worktree: string, nowMs?: number): number | null;

/** 🔎️ Whether a rebaseline is in force, whatever its age. */
export function rebaseliningV1(worktree: string): boolean;

/** 🏅️ Whether a running native daemon promotes the record it runs: not promoted yet, the binary it was started from, healthy, no rebaseline in force and a run of the promotion dwell. */
export function nativePromotionDueV1(input: Readonly<{ uptimeMs: number; running: string | null; sha256: string; healthy: boolean; promoted: boolean; rebaselineAgeMs: number | null }>, policy?: Readonly<{ promotionDwellMilliseconds: number }>): boolean;

/** 🚀️ Writes the promotion marker of the record of the binary `launched` when `nativePromotionDueV1` says so; resolves to whether a marker was written. */
export function promoteVerifiedNativeV1(store: string, options: Readonly<{ launched: string | undefined; uptimeMs: number; rebaselineAgeMs: number | null; healthy: boolean; flight: string; milliseconds: number; nowMs?: number; policy?: Readonly<{ promotionDwellMilliseconds: number }> }>): Promise<boolean>;

/** 🔏️ The proof of a promotion marker: the sha256 of its target, sha256, source digest, flight and time. */
export function nativePromotionProofV1(marker: Readonly<{ target: string; sha256: string; sourceDigest?: string | null; flight: string; promotedAtMs: number }>): string;

/** 🏅️ Whether `marker` promotes `record`: exactly the promotion members, version 1, matching target, sha256 and source digest, and a valid proof. */
export function nativePromotionHoldsV1(record: Readonly<{ target: string; sha256: string; sourceDigest?: string | null }>, marker: unknown): boolean;

/** 📌️ Writes the promotion marker of a published native binary (the newest one without `sha256`); throws when none is published or the flight is invalid. */
export function promoteNativeV1(store: string, options: Readonly<{ target?: string; sha256?: string; flight: string; nowMs?: number }>): { readonly promoted: boolean; readonly already: boolean; readonly target: string; readonly sha256: string };

/** 🧮️ The upgrade rule of the native schema (`UpgradeCase` of its fixture). */
export function nativeUpgradeV1(input: Readonly<{ records: readonly NativeRecordV1[]; installed: NativeInstalledV1; target: string; nowMs: number }>): { readonly action: "none" | "current" | "stage"; readonly sha256: string | null };
/** 📖️ The records of `target` read without blocking the event loop: every read of the store is bounded by `milliseconds`; unreadable or invalid rows are skipped. */
export function nativeRecordsBoundedV1(store: string, target: string, milliseconds: number): Promise<readonly (NativeRecordV1 & { readonly directory: string; readonly promoted: boolean; readonly withdrawn: string | null })[]>;
/** 🚧️ Whether the native engine of `entry` may take over: not the `script` engine, not the `rust` engine inside a repo checkout, and a native binary exists. */
export function nativeUpgradeAllowedV1(entry: string, environment: Readonly<Record<string, string | undefined>>): boolean;
/** 📌️ The `createdMs` of the code the store pins, or `undefined` when no pin or seal can be read (then no floor applies). */
export function pinFloorV1(store: string, limits: Readonly<{ storeMs: number }>): Promise<number | undefined>;
/** 🚧️ Whether a sealed code created at `createdMs` may run as a fallback: never one created before the floor. */
export function aboveFloorV1(createdMs: number, floor: number | undefined): boolean;
/** 🩺️ The reason a daemon did not start: `reason` extended by the `reason` of a start-failure record at or after `sinceMs`, bounded to 1500 characters. */
export function startFailureV1(root: string, sinceMs: number, reason: string): string;

/** 📖️ The records of a target in the store, newest first. */
export function nativeRecordsV1(store: string, target: string): readonly (NativeRecordV1 & { readonly directory: string; readonly promoted: boolean; readonly withdrawn: string | null })[];
/** 📤️ Publishes a binary as the native binary of a target; resolves to whether a record was written. */
export function publishNativeV1(store: string, file: string, options: Readonly<{ target?: string; sourceDigest?: string | null; generation?: string | null; publisher: string; nowMs?: number; release?: Readonly<{ receipt: string; inputs: string; dispatcher?: string }> }>): boolean;
/** 📤️ Publishes the entry of the shipped updaters (`<store>/v1/bootstrap/code/<source digest>`) for a record; resolves to whether an entry was written. */
export function publishBootstrapV1(store: string, record: Readonly<{ target: string; sha256: string; sourceDigest: string | null; publishedAtMs: number; directory: string }>): boolean;
/** 🛡️ The source digests that the records of every target (or of the given one) name. */
export function nativeSourceDigestsV1(store: string, target?: string): readonly string[];
/** 🛰️ Stages the newest published native binary of this platform when the rule says so (payload, self-check and source digest verified). */
export function upgradeNativeFromStoreV1(entry: string, store: string, environment: Readonly<Record<string, string | undefined>>, limits: EntryLimitsV1, say?: (line: string) => void, nowMs?: number, hold?: Readonly<{ uptimeMs: number; rebaselineAgeMs: number | null; policy?: Readonly<{ takeoverDwellMilliseconds: number; takeoverQuietMilliseconds: number; rebaselineHoldMaximumMilliseconds: number }> }>): Promise<{ readonly action: "none" | "current" | "staged" | "refused" | "held"; readonly digest: string | null; readonly sourceDigest?: string | null; readonly reason?: string }>;
/** 🔏️ The self-check of a native binary and the digest of the native sources it reports. */
export function nativeSelfCheckV1(file: string, environment: Readonly<Record<string, string | undefined>>, limits: EntryLimitsV1): Promise<{ readonly ok: boolean; readonly digest: string | null; readonly reason?: string }>;
/** 🔄️ The upgrade a boot cycle gives an installed native binary before it starts the daemon (`auto` engine only); never throws. */
export function adoptNativeV1(entry: string, store: string | undefined, environment: Readonly<Record<string, string | undefined>>, limits: EntryLimitsV1, say?: (line: string) => void): Promise<"none" | "current" | "staged" | "refused">;
/** 🩺️ The health gate of the native daemon: fetches the binary when it is missing, self-checks it once per binary and records the pass in `native/gate.json`; resolves to whether the native daemon may run. */
export function gateNativeV1(entry: string, store: string | undefined, environment: Readonly<Record<string, string | undefined>>, limits: EntryLimitsV1, say?: (line: string) => void): Promise<boolean>;
export interface LogPolicyV1 { readonly maximumBytes: number; readonly keep: number; readonly intervalMilliseconds: number; readonly files: Readonly<Record<string, readonly string[]>>; }
/** 🪵️ The policy of the service log (size bound, kept copies, check interval, per-platform file). */
export const logPolicyV1: LogPolicyV1;
/** 🕰️ One log line with its UTC time. */
export function stampLineV1(now: number, line: string): string;
/** 🧵️ Cuts a byte stream into lines and writes each with its time. */
export function stampedWriterV1(write: (text: string) => void, now?: () => number): { push(chunk: string | Uint8Array): void; flush(): void };
/** ♻️ Cuts one log file by copy and truncate when it exceeds the policy; answers whether it cut. */
export function rotateLogV1(file: string, policy?: LogPolicyV1, io?: Record<string, (...args: any[]) => any>): boolean;
/** 🛡️ Starts the periodic cut of the service log of this platform. */
export function startLogRotationV1(policy?: LogPolicyV1, platform?: string, home?: string): ReturnType<typeof setInterval> | undefined;
/** 📡️ The policy of the boot channel (`BootChannel` of the entry schema). */
export const bootChannelPolicyV1: Readonly<{ maximumAttempts: number; backoffMilliseconds: number; backoffMaximumMilliseconds: number; intervalMilliseconds: number; installTimeoutMilliseconds: number; stateFile: string; bootFiles: readonly string[]; closureFile: string; closureSource: string; readerFile: string; readerSource: string; messages: Readonly<Record<string, Readonly<{ en: string; de: string }>>> }>;
/** ⏳️ The wait before attempt number `attempts + 1`: doubling per failed attempt, bounded. */
export function bootChannelBackoffV1(attempts: number, backoffMs?: number, maximumMs?: number): number;
/** ⚖️ The verdict of the boot channel for one pinned snapshot. */
export function bootChannelVerdictV1(input: Readonly<{ pinned: string | null; complete: boolean; snapshotBoot: number | null; installedBoot: number; stateDigest: string | null; attempts: number; nextMs: number; nowMs: number }>, policy?: typeof bootChannelPolicyV1): Readonly<{ action: "idle" | "wait" | "stop" | "install"; reason: string }>;
/** 📡️ One step of the boot channel; resolves to `idle`, `wait`, `stop`, `installed`, `current`, `refused` or `cancelled`. It never reads or writes `retired.json`. */
export function bootChannelV1(options: Readonly<{ entry: string; store: string | undefined | null; worktree: string; moduleRel: string; environment?: Readonly<Record<string, string | undefined>>; limits?: EntryLimitsV1; say?: (line: string) => void; signal?: AbortSignal; now?: number; spawned?: () => void }>): Promise<string>;
/** 📌️ The snapshot the boot channel follows: the first complete pin, else the newest complete snapshot. */
export function bootChannelPickV1(pins: readonly string[], snapshots: readonly Readonly<{ digest: string; createdMs: number; complete: boolean }>[]): string | null;
/** 🧹️ The disk floor of the sealed gate and the free bytes of the account's volume (`undefined` without a sealed gate). */
export function diskPressureV1(entry: string, environment?: Readonly<Record<string, string | undefined>>, free?: () => number): { readonly floorBytes: number; readonly freeBytes: number; readonly below: boolean } | undefined;
/** 🧹️ Starts the gate's `collect` in a child process of its own when the free space is below the floor of the sealed gate; never waited for. */
export function freeDiskInBackgroundV1(options: { readonly entry: string; readonly environment?: Readonly<Record<string, string | undefined>>; readonly state?: { child: { exitCode: number | null; signalCode: string | null } | null; atMs: number }; readonly intervalMs?: number; readonly now?: number; readonly say?: (line: string) => void; readonly free?: () => number }): { readonly action: "skipped" | "started" };
/** 🚨️ Writes the boot fault of an origin when the last attempts of this boot ended alike; resolves to whether it wrote one. */
export function recordBootFaultV1(root: string, attempts: readonly Readonly<{ outcome: unknown }>[], limits: Readonly<{ faultCount: number }> & Readonly<Record<string, unknown>>): Promise<Readonly<{ version: 1; originId: string; count: number; reason: string; source: unknown; wallMs: number }> | null>;
/** 🔎️ The files of the import closure of the sealed gate that the installed gate directory lacks, by existence; `null` when the closure cannot be read from the sealed gate. */
export function gateClosureMissingV1(options: Readonly<{ entry: string; environment?: Readonly<Record<string, string | undefined>>; platform?: string }>): Readonly<{ missing: readonly string[] | null }>;
/** 🩹️ Heals a dead gate: restores it and its closure from the sealed gate, or refreshes it from the source `from` when the sealed gate cannot. */
export function healGateV1(options: Readonly<{ entry: string; from: string; environment?: Readonly<Record<string, string | undefined>>; platform?: string }>): Readonly<{ action: string; [key: string]: unknown }>;

/** 🛟️ Puts the gate back from the sealed source of the boot program when the installed copy differs. */
export function restoreGateV1(options: Readonly<{ entry: string; environment?: Readonly<Record<string, string | undefined>>; platform?: string }>): Readonly<{ action: string; [key: string]: unknown }>;
/** 🚪️ Refreshes the installed copy of the fleet gate of this machine from the mesh module of the source this boot program is installed from. */
/** 🧩️ The relative non-JSON imports of the gate program. */
export function gateCompanionsV1(program: string): string[];
/** 🧩️ The whole transitive relative import closure of the gate, inside the mesh directory. */
export function gateClosureV1(program: string, read: (path: string) => string): string[];
/** 🧹️ Removes the `.refresh-*` candidates of `directory` older than `olderThanMs`; answers the number removed. */
export function sweepRefreshCandidatesV1(directory: string, olderThanMs: number, nowMs?: number): number;
export function refreshGateV1(options: Readonly<{ from: string; environment?: Readonly<Record<string, string | undefined>>; platform?: string; entry?: string; source?: string }>): Readonly<{ action: string; [key: string]: unknown }>;
/** 🏃️ The run folders the product bound lets go. */
export function selectRunFoldersV1(entries: readonly Readonly<{ name: string; newestMs: number; record: Readonly<{ state?: string; pid?: number; exitCode?: number }> | null }>[], now: number, bound: Readonly<{ directoryPattern: string; keepNewest: number; maximumAgeMilliseconds: number; failedMaximumAgeMilliseconds: number }>, alive: (pid: number) => boolean): string[];
/** 🧹️ Applies `selectRunFoldersV1` to the runs of a worktree; answers the removed names. */
export function pruneRunsV1(worktree: string, now?: number, alive?: (pid: number) => boolean): string[];
/** 👣️ One step of progress of this boot program, for the watchdog. */
export const bootProgressV1: () => void;
/** 🐕️ The watchdog of the boot program, a thread of its own. */
/** ♻️ Whether a ready receipt asks for a graceful reload of exactly this worker. */
export function gracefulReloadV1(receipt: unknown, pid: number, token: string): boolean;
/** 🐕️ One poll of the progress watchdog as a pure step. */
export function watchdogVerdictV1(poll: Readonly<{ counter: number; last: number; since: number; now: number; stallMs: number }>): Readonly<{ last: number; since: number; stalledMs: number | null }>;
export function startWatchdogV1(options: Readonly<{ entry: string; pid?: number; stallMs: number; pollMs?: number; kill?: boolean }>): Readonly<{ stop: () => void; worker: unknown }>;
/** 🔒️ Reads the `daemon.lock` of a worktree without ever blocking. */
export function lockHolderV1(worktree: string): Readonly<{ state: string; pid: number | null; startMs?: number | null; ageMs?: number; kind?: string }>;
/** 🫀️ Whether the daemon a lock record names lives (identity of the fleet gate; `ageMs` is the age of the lock file). */
export function holderAliveV1(record: Readonly<{ pid: number; startMs?: number | null }>, ports?: Readonly<{ ageMs?: number; exists?: (pid: number) => boolean; read?: (pid: number) => unknown }>): boolean;
/** 🧽️ Clears the replica tmp folder when no daemon of the worktree is alive; the number removed, or `null`. */
export function clearReplicaTmpV1(worktree: string, alive?: (record: Readonly<{ pid: number; startMs?: number | null }>, ports?: Readonly<{ ageMs?: number }>) => boolean): number | null;
/** 🧹️ Keeps the newest code seals of `<entry>/code` and removes the older ones. */
export function pruneSnapshots(entry: string, keep: number): void;

/** 🚪️ Enrols this machine into the mesh by itself through `mesh.mjs enrol`, bounded and never throwing. */
export function enrolMeshV1(input:{directory:string;worktree:string;runtime?:string;timeoutMs?:number;run?:(command:string,args:string[],options:object)=>{status:number|null}}):{ok:boolean;status:number|null};

/** 📜️ The attempts of the boot stage as plain lines, newest last: per attempt its time, source, digest and outcome, then the last lines the code printed (`<entry>/attempts.txt`, on the closed list of the gate verb `log`). */
export function attemptsTextV1(attempts: readonly Readonly<Record<string, unknown>>[], keep?: number, lines?: number): string;
/** 🧮️ The constants of the escalating kill limit of a blocked event loop. */
export const blockKillPolicyV1: Readonly<{ streakWindowMs: number; maximumDoublings: number }>;
/** 🔁️ How many blocked ends in a row the record of the last one stands for (0 when it is older than the window). */
export function blockedStreakV1(record: Readonly<{ streak?: unknown; wallMs?: unknown }> | undefined | null, nowMs: number, windowMs?: number): number;
/** 📈️ The lag of the event loop at which a running daemon is ended: `killMs` doubled once per blocked end in a row, never above `readyMs`. */
export function blockKillLimitV1(killMs: number, readyMs: number, streak: number, maximumDoublings?: number): number;
/** 🩻️ Writes the thread table and, on Linux, the memory, I/O and pressure the kernel counts for a blocked process to `file`; answers whether it wrote. */
export function blockedEvidenceV1(pid: number, file: string, milliseconds: number, platform?: string): Promise<boolean>;

/** 🩹️ Whether a start failure says that the worktree lacks files its code imports (an incomplete worktree) and not that its code is wrong. */
export function incompleteWorktreeV1(why: unknown): boolean;
/** 💧️ Puts the files of an intact sealed code that the worktree lacks into the worktree, never replacing one that is there, each verified by its sha256; stops at the deadline. */
export function hydrateWorktreeV1(options: Readonly<{ root: string; directory: string; deadlineMs?: number; now?: () => number }>): Readonly<{ created: number; present: number; refused: number; partial: boolean }>;

/** 🗒️ Wraps the sink of the notices of the boot stage so that its last lines are also kept in `<entry>/notes.txt`. */
export function notesV1(entry: string, say: ((line: string) => void) | undefined, keep?: number, now?: () => number): (line: string) => void;

/** 🧺️ The sealed codes this machine already holds, newest first, as donors of the bytes of a code that is fetched. */
export function donorDirectoriesV1(root: string, entry: string): readonly Readonly<{ directory: string; createdMs: number; rows: ReadonlyMap<string, string> }>[];

/** 🔗️ The relative specifiers of one source text: static (type-only imports left out) and dynamic with a literal. */
export function relativeImportsV1(text: string): readonly Readonly<{ path: string; static: boolean }>[];
/** 🕳️ The files that the static relative imports of a sealed code name but the seal does not hold, from the sources that start the daemon. */
export function sealedMissingImportsV1(directory: string, entries?: readonly string[]): readonly Readonly<{ path: string; target: string }>[];
/** 📌️ The files of the code a worktree supervisor runs: every source of the module, its code sidecar scripts and the closure of their relative imports. */
export function closureRowsV1(root: string, moduleRel: string, script: string): readonly Readonly<{ path: string; sha256: string }>[];
