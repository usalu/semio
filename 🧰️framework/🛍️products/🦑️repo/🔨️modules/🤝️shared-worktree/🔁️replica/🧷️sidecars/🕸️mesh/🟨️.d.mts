/** 🕸️ Declares the mesh script for its TypeScript consumers (tests, healer and the sidecar host); the script itself stays a plain `.mjs` so it runs without a type step. */
import type { BuildOutputsPortsV1 } from "./🧹️build-outputs/🟨️.mjs";
import type { ServiceReportV1, ServiceRunV1 } from "./🩺️service/🟨️.mjs";
export type { ServiceReportV1, ServiceRunV1 } from "./🩺️service/🟨️.mjs";
export type MeshRowV1 = Readonly<Record<string, any>>;
/** 🖥️ The platform names of the mesh. */
export type MeshPlatformV1 = "macos" | "windows" | "linux";
/** 📐️ The mesh schema document. */
export const meshSchemaV1: MeshRowV1;
/** 📐️ The mesh policy (`Policy` of the schema). */
export const meshPolicyV1: MeshRowV1;
/** 🗣️ A typed mesh notice, both languages filled in. */
export function meshNoticeV1(key: string, params?: Readonly<Record<string, unknown>>): Readonly<{ key: string; params: Readonly<Record<string, string>>; en: string; de: string }>;
/** 🔎️ The verdict on a hardware address as a wake-on-LAN target. */
export function meshMacVerdictV1(mac: string, policy?: MeshRowV1): "usable" | "malformed" | "zero" | "placeholder" | "multicast" | "locally-administered";
/** 🛣️ The device of the default route from the platform's route output. */
export function meshRouteDeviceV1(platform: MeshPlatformV1, text: string): string | null;
/** 🏷️ The hardware address of a device from the platform's address listing. */
export function meshHardwareAddressV1(platform: MeshPlatformV1, text: string, device: string): string | null;
/** 🧲️ The hardware address of the interface that carries the default route of this machine. */
export function meshDefaultRouteMacV1(platform?: MeshPlatformV1, execute?: (command: string, args: string[]) => Readonly<{ status: number | null; stdout: string }>): string | null;
/** 🖥️ The mesh platform name of a Node platform. */
export const meshPlatformV1: (platform?: string) => MeshPlatformV1;
/** 🔑️ The fingerprint of a public key. */
export function meshFingerprintV1(publicKey: string): string;
/** 🚪️ The verdict on one gate command. */
export function meshGateVerdictV1(command: string, policy?: MeshRowV1): MeshRowV1 & { readonly ok: boolean };
/** 🔄️ Whether a key of this age rotates or stays. */
export const meshRotationV1: (createdMs: number, nowMs: number, policy?: MeshRowV1) => "rotate" | "keep";
/** 📇️ The roster entries that are not revoked and not expired. */
export function meshUsableRosterV1(roster: readonly MeshRowV1[], revocations: readonly MeshRowV1[], nowMs: number, policy?: MeshRowV1, originKeys?: MeshRowV1): MeshRowV1[];
/** 🔑️ The `authorized_keys` text of the usable roster. */
export function meshAuthorizedKeysV1(input: MeshRowV1): string;
/** 🔑️ The `known_hosts` text of the usable roster. */
export function meshKnownHostsV1(input: MeshRowV1): string;
/** 🔑️ The host key active at `nowMs`. */
export function meshActiveHostKeyV1(keys: readonly MeshRowV1[], nowMs: number): MeshRowV1 | undefined;
/** 📂️ The mesh directory of this account. */
export function meshDirectoryV1(environment?: Readonly<Record<string, string | undefined>>, platform?: MeshPlatformV1): string;
/** 📂️ The installed entry directory of the mesh. */
export function meshEntryDirectoryV1(environment?: Readonly<Record<string, string | undefined>>, platform?: MeshPlatformV1): string;
/** 🧰️ The first existing binary of a kind on a platform. */
export function meshBinaryCandidatesV1(kind: string, platform?: MeshPlatformV1, managedDirectory?: string | null, policy?: MeshRowV1): string[];
/** 🧰️ The directory of the pinned OpenSSH in the answer of `repo tools list --json`, `null` without one. */
export function meshManagedDirectoryV1(listing: unknown, policy?: MeshRowV1): string | null;
/** 🧭️ The files the repo command is looked for, in order. */
export function meshRepoCandidatesV1(platform?: MeshPlatformV1, environment?: Readonly<Record<string, string | undefined>>, policy?: MeshRowV1, entryDirectory?: string): string[];
/** 🔐️ The `icacls` arguments that leave a file to the account and SYSTEM. */
export function meshAclArgumentsV1(file: string, user: string): string[];
/** 🧰️ Asks the repo tool system where the pinned OpenSSH lives. */
export function meshManagedDirectoryReadV1(platform?: MeshPlatformV1, input?: {policy?: MeshRowV1; environment?: Readonly<Record<string, string | undefined>>; nowMs?: number; worktree?: string; execute?: (command: string, args: string[]) => Readonly<{status: number | null; stdout: string}>}): string | null;
/** 🧰️ Starts the provisioning of the pinned OpenSSH when no sshd exists. */
export function meshEnsureToolV1(input: {directory: string; platform?: MeshPlatformV1; policy?: MeshRowV1; nowMs?: number; worktree?: string; environment?: Readonly<Record<string, string | undefined>>; ports?: {repo?: (candidates: readonly string[]) => string | undefined; start?: (command: string, args: readonly string[], cwd: string | undefined) => void}}): MeshRowV1 | undefined;
/** 🔐️ Restricts the key files of the mesh directory to the account on Windows. */
export function meshHardenWindowsV1(directory: string, files: readonly string[], user: string, platform?: MeshPlatformV1, execute?: (command: string, args: string[]) => Readonly<{status: number | null; stdout?: string; stderr?: string}>): MeshRowV1[];
export function meshBinaryV1(kind: string, platform?: MeshPlatformV1, managed?: () => string | null): string | undefined;
/** 🗂️ The store paths of the mesh. */
export function meshStorePathsV1(storeRoot: string): Readonly<Record<string, any>>;
/** 📇️ The roster, the revocations and the state rows of the store, validated by `validate`. */
export function meshReadStoreV1(storeRoot: string, validate?: (definition: string, value: unknown) => boolean): Readonly<{ roster: readonly MeshRowV1[]; revocations: MeshRowV1; originKeys: MeshRowV1; refused: ReadonlyArray<Readonly<{ name: string; reason: string; error?: string }>> }>;
/** 🚫️ Appends one revocation row. */
export function meshRevokeV1(storeRoot: string, row: MeshRowV1): MeshRowV1;
/** 🔑️ Ensures the keys of one kind exist and rotate in time. */
export function meshEnsureKeysV1(directory: string, origin: string, kind: string, nowMs: number, revokedKeys: ReadonlySet<string> | readonly string[], platform?: MeshPlatformV1, policy?: MeshRowV1): Readonly<{ keys: readonly MeshRowV1[]; notices: readonly MeshRowV1[] }>;
/** 🚪️ The gate command line of this platform. */
export function meshGateCommandV1(directory: string, platform?: MeshPlatformV1): string;
/** 📜️ The launch scripts by file name. */
export function meshLaunchScriptsV1(): Readonly<Record<string, string>>;
/** ⚙️ The `sshd_config` text. */
export function meshSshdConfigV1(input: MeshRowV1): string;
/** 🛎️ The service definition file and text of this platform. */
export function meshServiceDefinitionV1(directory: string, platform?: MeshPlatformV1, home?: string): Readonly<{ file: string; text: string }>;
/** 🛎️ The state of the mesh service. */
export function meshServiceStateV1(platform?: MeshPlatformV1): string;
/** 🛎️ Installs the service definition; answers the notice when it changed something. */
export function meshInstallServiceV1(directory: string, platform?: MeshPlatformV1): MeshRowV1 | undefined;
/** 📥️ Installs this gate locally with its import closure; false when a newer gate is installed. */
export function meshInstallLocalGateV1(directory: string): boolean;
/** 🧱️ Provisions the mesh of this machine. */
export function meshProvisionV1(input: MeshRowV1): MeshRowV1 & Readonly<{ roster: readonly MeshRowV1[] }>;
/** 📞️ Calls a peer over ssh. */
export function meshCallV1(input: MeshRowV1): Promise<MeshRowV1>;
/** 🔎️ The stopped processes and zombies of this machine. */
export function meshProcessCensusV1(directory: string, nowMs?: number, platform?: MeshPlatformV1, environment?: Readonly<Record<string, string | undefined>>): MeshRowV1;
/** 📂️ The host capacity directory of the machine. */
export function meshHostCapacityDirectoryV1(platform?: MeshPlatformV1, environment?: Readonly<Record<string, string | undefined>>): string;
/** 🧾️ Removes held-change evidence a marker has named for long enough and reports what it freed. */
export function meshRemoveHeldEvidenceV1(directory: string, worktree: unknown, nowMs: number, policy?: MeshRowV1): Readonly<{ bytes: number; files: number }>;
/** 🪪️ The pids the warden of the machine holds stopped on purpose. */
export function meshWardenHeldV1(platform?: MeshPlatformV1, environment?: Readonly<Record<string, string | undefined>>, alive?: (pid: number) => boolean): Set<number>;
/** 🌡️ The memory pressure of the machine: normal, warn, critical or unknown. */
export function meshPressureV1(platform?: MeshPlatformV1, nowMs?: number, environment?: Readonly<Record<string, string | undefined>>, policy?: MeshRowV1): "normal" | "warn" | "critical" | "unknown";
/** 🩹️ The plan of the self-heal for stopped processes (pure). */
export function meshPausedPlanV1(input: MeshRowV1, policy?: MeshRowV1): Readonly<{ calm: boolean; resume: number[]; held: number[]; waiting: number[]; exhausted: number[] }>;
/** 🛟️ One tick of the worker-local self-heal. */
export function meshPausedHealV1(directory: string, state: Record<string, any>, options?: MeshRowV1): Readonly<{ pressure: string; plan: MeshRowV1; events: readonly MeshRowV1[] }>;
/** 🪦️ How many orphans of the allow-listed child scripts the machine holds. */
export function meshOrphanCountV1(platform?: MeshPlatformV1): number;
/** 🚪️ The status of the gate. */
export function meshGateStatusV1(directory: string, platform?: MeshPlatformV1, nowMs?: number, partsMilliseconds?: number): Readonly<{ version: 1; platform: MeshPlatformV1; wallMs: number; boot: MeshRowV1 | null; disk: MeshRowV1 | null; blocked: MeshRowV1 | null; mounts: readonly MeshRowV1[] | null; [key: string]: any }>;
/** ▶️ Resumes the stopped agent processes `pids`. */
export function meshResumeV1(directory: string, pids: readonly (string | number)[], platform?: MeshPlatformV1, policy?: MeshRowV1, environment?: Readonly<Record<string, string | undefined>>, kill?: (pid: number, signal: string) => unknown): Readonly<{ resumed: { pid: number; comm: string }[]; refused: number[]; held: number[] }>;
/** 🧹️ Reaps the parents of zombies. */
export function meshReapV1(directory: string, platform?: MeshPlatformV1, policy?: MeshRowV1): Promise<MeshRowV1>;
/** 📜️ The answer of the read-only gate verb `log`. */
export function meshLogV1(platform?: MeshPlatformV1, nowMs?: number, policy?: MeshRowV1, home?: string): Readonly<{ version: 1; platform: MeshPlatformV1; wallMs: number; files: readonly Readonly<{ name: string; bytes: number | null; ageMs: number | null; tail: readonly string[] | null }>[] }>;
/** 🛂️ The answer of the read-only gate verb `service`: launchd jobs or systemd user units, fleet host binaries and TCC lines, all named by `Policy.serviceReport`. */
export function meshServiceV1(platform?: MeshPlatformV1, nowMs?: number, ports?: Readonly<{ home?: string; run?: ServiceRunV1; environment?: NodeJS.ProcessEnv | undefined }>): ServiceReportV1;
/** 🔢️ The version of the gate script. */
export const meshGateVersionV1: number;
/** 🔢️ The gate version a script text declares, `0` when it declares none. */
export const meshGateVersionOfV1: (text: unknown) => number;
/** 🥾️ What the boot program of this machine knows about itself. */
export function meshBootStatusV1(platform?: MeshPlatformV1, nowMs?: number): Readonly<{ stall: MeshRowV1 | null; engine: string; [key: string]: any }>;
/** 🧱️ The `boot` and `disk` blocks of `status`, computed in a killable child. */
export function meshStatusPartsV1(directory: string, platform: MeshPlatformV1, nowMs: number, partsMilliseconds?: number): Readonly<{ boot: MeshRowV1 | null; disk: MeshRowV1 | null; blocked: MeshRowV1 | null }>;
/** 🗂️ The mount table below the home folder, the worktree and `/Volumes`, `null` when it did not answer. */
export function meshMountsV1(platform?: MeshPlatformV1, worktree?: string): readonly MeshRowV1[] | null;
/** 🔎️ What `lstat` of `path` answers, asked in a killable child. */
export function meshPathKindV1(path: string): "file" | "directory" | "symlink" | "fifo" | "socket" | "device" | "missing" | "error" | "no-answer";
/** 🏷️ The BSD file flags of `path`, `null` off macOS or without an answer. */
export function meshPathFlagsV1(path: string, platform?: MeshPlatformV1): string | null;
/** 🚪️ Whether the first byte of `path` can be read, asked in a killable child. */
export function meshPathOpenV1(path: string): "opens" | "denied" | "missing" | "error" | "blocked";
/** 📊️ The sizes of the disk categories, largest first. */
export function meshDiskCensusV1(platform?: MeshPlatformV1, environment?: Readonly<Record<string, string | undefined>>, budgetMs?: number, outputPorts?: Partial<BuildOutputsPortsV1>): MeshRowV1[];
/** 🧮️ The disk block of `status`. */
export function meshDiskStatusV1(directory: string, platform?: MeshPlatformV1, nowMs?: number, environment?: Readonly<Record<string, string | undefined>>): Readonly<{ categories: MeshRowV1[]; [key: string]: any }>;
/** 🧯️ The text of a failed command. */
export const meshCommandFailureV1: (out: Readonly<{ stderr?: string | null; status?: number | null; signal?: string | null; error?: Readonly<{ code?: string; message?: string }> }>, command: string) => string;
/** 🆔️ Whether the replica service runs under another pid than `before` within the confirm window. */
export function meshReplicaChangedV1(before: number | null, platform: MeshPlatformV1, policy?: MeshRowV1, pidOf?: (platform: MeshPlatformV1) => number | null, sleep?: (milliseconds: number) => void): boolean;
/** 🧩️ Installs the native binary a sealed snapshot carries, `null` when it carries none. */
export function meshAdoptNativeV1(entry: string, directory: string, digest: string, platform?: MeshPlatformV1): Promise<MeshRowV1 | null>;
/** 🩹️ Loads the replica agent again (macOS) when launchd lost it but its property list exists; answers whether it did. */
export function meshRegisterReplicaV1(platform?: MeshPlatformV1, home?: string): boolean;
/** 🔁️ Restarts the replica daemon of this machine. */
export function meshRestartReplicaV1(platform?: MeshPlatformV1, ports?: Readonly<{ run?: (command: string, args: readonly string[]) => Readonly<{ status: number | null; stdout: string; stderr: string }>; pidOf?: (platform: MeshPlatformV1) => number | null; stageOf?: (platform: MeshPlatformV1) => number | null; alive?: (pid: number) => boolean; kill?: (pid: number, signal: string) => void; sleep?: (milliseconds: number) => void }>): MeshRowV1;
export type MeshReadyStateV1 = Readonly<{ readyState: "started" | "off" | "failed" | "unknown"; switch: string | null; failure: string | null }>;
/** 🔦️ What the role-state record of the build agent says about its readiness role to a gate that restarted the agent `pid` at `sinceMs`. */
export function meshReadyStateV1(record: unknown, pid: number, sinceMs: number, policy?: MeshRowV1): MeshReadyStateV1;
/** 🚑️ Restarts the readiness role of this machine by ending the process tree of its `build-agent` (and a readiness process that outlived it); the replica supervisor starts a fresh agent, whose role-state record names the readiness state. */
export function meshRestartReadyV1(platform?: MeshPlatformV1, ports?: Readonly<{ worktree?: string; alive?: (pid: number) => boolean; now?: () => number; sleep?: (milliseconds: number) => void; signal?: (pid: number, name: "SIGTERM" | "SIGKILL") => void }>): Readonly<{ before: number | null; after: number | null; ended: readonly number[]; recordAgeMs: number | null; restarted: false; reason: "no-agent" }> | (Readonly<{ before: number | null; after: number; ended: readonly number[]; recordAgeMs: number | null; restarted: true }> & MeshReadyStateV1);
/** 🩺️ Why a restart brought no daemon up, from the state of the boot stage, in both languages. */
export function meshRestartFailureV1(before: number | null, after: number | null, platform?: MeshPlatformV1, windowSeconds?: number): string;
/** 🗄️ What a rebaseline kept under `.cache/f/lost/`. */
export function meshLostFactsV1(worktree: string, policy?: MeshRowV1): MeshRowV1 | null;
/** 🔌️ Removes the pause switch of the replica of this worktree. */
export function meshSyncOnV1(platform?: MeshPlatformV1): MeshRowV1;
/** 🔇️ Writes the pause switch of the worktree; the twin of `meshSyncOnV1`. */
export function meshSyncOffV1(platform?: MeshPlatformV1): MeshRowV1;
export type MeshOrphanRowV1 = {pid: number; ppid: number; etimeSeconds: number; args: string};
export type MeshOrphanUploaderPolicyV1 = {marker: string; parentFlag: string; maximumAgeSeconds: number};
export type MeshOrphansPolicyV1 = {allowList: readonly string[]; minimumAgeSeconds: number; graceMilliseconds: number; uploader?: MeshOrphanUploaderPolicyV1};
export function meshOrphanRowsV1(rows: readonly MeshOrphanRowV1[], worktree: string, policy?: Pick<MeshOrphansPolicyV1, "allowList" | "minimumAgeSeconds"> & {uploader?: MeshOrphanUploaderPolicyV1}, alive?: (pid: number) => boolean): MeshOrphanRowV1[];
export function meshProcessAliveV1(pid: number): boolean;
export function meshEndOrphansV1(platform?: MeshPlatformV1, options?: {worktree?: string; policy?: MeshOrphansPolicyV1; rows?: () => readonly MeshOrphanRowV1[]; kill?: (pid: number, signal: string) => boolean; sleep?: (milliseconds: number) => Promise<void>}): Promise<{ended: {pid: number}[]; count: number; killed: number[]}>;
/** 🧭️ The bytes of the rebaseline marker. */
export function meshRebaselineMarkerV1(atMs: number, policy?: MeshRowV1): string;
/** 📂️ The answer of the gate verb `listing`: the children of the directories `{dirs}` of the stdin JSON below the worktree, bounded and resumable through `rest`. */
export function meshListingV1(stream: AsyncIterable<Buffer>, platform?: MeshPlatformV1, policy?: MeshRowV1): Promise<MeshRowV1>;
/** 📖️ The answer of the gate verb `read`: the files `{paths}` of the stdin JSON, whole and read-only, bounded per call, per file and in all. */
export function meshReadV1(stream: AsyncIterable<Buffer>, platform?: MeshPlatformV1, policy?: MeshRowV1): Promise<MeshRowV1>;
/** 🗃️ The answer of the read-only gate verb `lost`: the rounds set aside under `.cache/f/lost`, listed or read by round name. */
export function meshLostV1(stream: AsyncIterable<Buffer>, platform?: MeshPlatformV1, policy?: MeshRowV1): Promise<MeshRowV1>;
/** 🧺️ The answer of the gate verb `sweep-lost`: moves the files `{rows}` of the stdin JSON under `<worktree>/.cache/f/lost/<stamp>/`. */
export function meshSweepLostV1(stream: AsyncIterable<Buffer>, platform?: MeshPlatformV1, policy?: MeshRowV1, nowMs?: number): Promise<MeshRowV1>;
/** 🔄️ Marks (or with `cancel` unmarks) this worktree for a receive-only rebaseline and restarts the replica. */
export function meshRebaselineV1(cancel: boolean, platform?: MeshPlatformV1, nowMs?: number, restart?: (platform?: MeshPlatformV1) => MeshRowV1): MeshRowV1;
/** 📦️ The bytes of the adoption stream of this directory. */
export function meshAdoptStreamV1(directory: string): Generator<Uint8Array>;
/** 🔒️ Pins a sealed code snapshot of the store against its pruner for the length of a stream (a lease file, refreshed, released at the end). */
export function meshAdoptLeaseV1(storeRoot: string, digest: string, now?: () => number, policy?: MeshRowV1): Readonly<{ file: string; refresh: () => void; release: () => void }>;
/** 🚰️ The stdin writer that streams the sealed snapshot `digest` of the store into the gate verb `adopt`. */
export function meshAdoptStdinV1(storeRoot: string, digest: string): (stdin: NodeJS.WritableStream) => void;
/** 📥️ Adopts the code of `digest` from `stream`. */
export function meshAdoptV1(digest: string, stream: AsyncIterable<Uint8Array> | Iterable<Uint8Array>, platform?: MeshPlatformV1, restart?: (platform: MeshPlatformV1) => unknown): Promise<MeshRowV1>;
/** 🖼️ One build image of a retirement round and what became of it. */
export type MeshImageRowV1 = Readonly<{ name: string; bytes: number; freedBytes: number; state: string; notice: MeshRowV1 }>;
/** 🗑️ What a collect round did. */
export type MeshCollectResultV1 = Readonly<{ floorBytes: number; freeBeforeBytes: number | null; freeAfterBytes: number | null; freedBytes: number; reached: boolean; cancelled?: boolean; steps: MeshRowV1[]; remaining: MeshRowV1[]; blocked: MeshRowV1[]; images: MeshImageRowV1[]; emergency?: MeshEmergencyRowV1[]; planned?: string[]; outputs?: MeshBuildOutputRowV1[] }>;
/** 🚨️ One row of the emergency tier of collect: a repository-owned rebuildable partition or tree, its bytes, the bytes freed at once and what happened. */
export type MeshEmergencyRowV1 = Readonly<{ id: string; kind: "partition" | "retained" | "tree"; bytes: number; freedBytes: number; state: "removed" | "retained-mounted" | "would-remove" | "kept" | "failed" | "timed-out" | "not-needed" | "absent"; notice: Readonly<Record<string, unknown>> }>;
/** 🖼️ The seams of the build image retirement of collect: free bytes, mounted, open holders, plain detach, cancellation and the spent time budget; each defaults to the system. */
export type MeshBuildOutputRowV1 = Readonly<{ rel: string; kind: "directory" | "log"; bytes: number; files: number; state: "removed" | "would-remove" | "kept" | "failed"; reason?: string; holders?: number[]; error?: string }>;
export interface MeshImagePortsV1 {
  only?: readonly string[];
  outputs?: Partial<BuildOutputsPortsV1>;
  emergency?: Partial<import("./🚨️emergency/🟨️.mjs").EmergencyPortsV1>;
  free?(): number | null;
  mounted?(mount: string): boolean;
  open?(mount: string): readonly number[];
  detach?(mount: string): boolean;
  cancelled?(): boolean;
  spent?(): boolean;
  nested?(mount: string): readonly string[];
  alive?(pid: number): boolean;
}
/** 🎯️ The reclaim thresholds derived from the hard floor: collect retires images and ledger trees below `trigger` until `target`. */
export function meshReclaimV1(floorBytes?: number, policy?: MeshRowV1): Readonly<{ trigger: number; target: number }>;
/** 🗃️ The collectable ledger trees of the worktree cache (native, tree, quiet or pid custody). */
export function meshLedgerTreesV1(worktree: string, ledger?: readonly string[]): MeshRowV1[];
/** 🗂️ Removes the unheld, aged, rebuildable entries of the ledger trees; stops when cancelled or the deadline passes. */
export function meshCollectLedgerV1(directory: string, worktree: string, nowMs: number, deadline: number, ports: MeshImagePortsV1, cancelled: () => boolean, emergency?: boolean, dryRun?: boolean, say?: (row: MeshRowV1) => void): Readonly<{ bytes: number; files: number; note?: string }>;
/** 🧭️ The rule for the folders of the native cache root that no ledger area declares: the root, the claimed first segments, the names never touched and the ledger ages; `undefined` without a native root. */
export function meshUndeclaredCacheV1(worktree: string, ledger?: readonly string[], policy?: MeshRowV1): Readonly<{ directory: string; claimed: ReadonlySet<string>; kept: ReadonlySet<string>; unusedAgeMs: number | null; quietMs: number }> | undefined;
/** 🗑️ Removes the undeclared folders of the native cache root that are idle, unheld and no mount point, biggest first below the hard floor and oldest first above it, until `until()` says the target is met. */
export function meshCollectUndeclaredV1(directory: string, worktree: string, nowMs: number, deadline: number, ports: MeshImagePortsV1, cancelled: () => boolean, emergency?: boolean, until?: () => boolean, environment?: Record<string, string | undefined>, policy?: MeshRowV1, dryRun?: boolean, say?: (row: MeshRowV1) => void): Readonly<{ bytes: number; files: number; note?: string }>;
/** 🗑️ Removes the `birth-*` partitions the cache opener set aside once they are unmounted and quiet for the declared age. */
export function meshCollectRetainedBirthsV1(directory: string, roots: readonly string[], nowMs: number, deadline: number, ports: MeshImagePortsV1, cancelled: () => boolean): Readonly<{ bytes: number; files: number; note?: string }>;
/** 🖼️ Retires build images below the reclaim trigger, least recently written first, never a held or recently written one. */
export function meshRetireImagesV1(directory: string, category: Readonly<{ roots: readonly string[] }>, floorBytes: number, nowMs: number, deadline: number, ports: MeshImagePortsV1): MeshImageRowV1[];
/** 🗑️ Collects the disk of this machine. */
export function meshCollectV1(directory: string, platform?: MeshPlatformV1, environment?: Record<string, string | undefined>, floorBytes?: number, nowMs?: number, imagePorts?: MeshImagePortsV1): MeshCollectResultV1;
/** 🗃️ How many gate transcripts are kept. */
export const meshTranscriptRetentionV1: Readonly<{ keep: number; slack: number }>;
/** 📼️ One gate transcript. */
export type MeshTranscriptV1 = Readonly<{ version: 1; id: string; peer: string; atMs: number; finishedAtMs: number; durationMs: number; command: string; exitCode: 0 | 1 | 77; stdout: string; stderr: string }>;
/** 💾️ Writes one owner-only gate transcript. */
export function meshWriteTranscriptV1(directory: string, record: MeshTranscriptV1, retention?: Readonly<{ keep: number; slack: number }>): "present" | "failed";
/** 🚪️ Runs one gated command for a peer. */
export function meshGateV1(peer: string, command: string | undefined, directory?: string, platform?: MeshPlatformV1): Promise<Readonly<{ status: number; answer: MeshRowV1 }>>;
/** 📋️ The report of the serve loop. */
export function meshServeReportV1(directory: string, nowMs?: number): MeshRowV1;
/** 🕸️ The serve loop of the mesh: runs until it is stopped; resolves to its exit code. */
export function meshServeV1(directory?: string, platform?: MeshPlatformV1): Promise<number>;
/** 🪪️ The addresses a machine publishes: the IPv4 addresses of its real adapters, virtual adapters left out. */
export function meshPublishedAddressesV1(table: Readonly<Record<string, readonly MeshRowV1[] | undefined>>, policy?: MeshRowV1): string[];
/** 🔬️ What a login probe says: ok when the gate answered, else the reason. */
export function meshProbeReasonV1(outcome: Readonly<{ status: number; answer?: unknown; error?: string }>): Readonly<{ ok: boolean; reason: string }>;
/** 🗓️ The peers whose login probe is due, at most a batch. */
export function meshProbeDueV1(input: MeshRowV1): string[];
/** 📡️ One probe round: the probes of the roster peers after pinging the due ones. */
export function meshProbeRoundV1(input: MeshRowV1): Promise<Readonly<Record<string, MeshRowV1>>>;
/** 🩻️ What the files of the worktree say about the daemon child while it hangs or loads, structured and without log text; null when `worktree` is not a string. */
export function meshDaemonFactsV1(worktree: string, nowMs?: number, alive?: (pid: number) => boolean): MeshRowV1 | null;
/** 🗂️ The categories of disk use the semio account of this machine owns, cheapest to rebuild first. */
/** 💽️ The attachment and release ports of a disk image among the build outputs (macOS). */
export function meshOutputImagePortsV1(environment?: Readonly<Record<string, string | undefined>>): Required<Pick<BuildOutputsPortsV1, "attachment" | "release">>;
export function meshDiskPlanV1(platform?: string, environment?: Readonly<Record<string, string | undefined>>, outputPorts?: Partial<BuildOutputsPortsV1>, discoverMs?: number): MeshRowV1[];
/** 🛖️ What the disk warden says about a stuck disk (level, futile passes, the one thing that helps), or undefined when it says nothing recent. */
export function meshDiskStuckV1(platform?: string, nowMs?: number, environment?: Readonly<Record<string, string | undefined>>): MeshRowV1 | undefined;
/** 📏️ The disk use of a tree or one file in bytes and files; it stops at `deadlineMs` and says `partial`. */
export function meshTreeSizeV1(root: string, deadlineMs?: number, skip?: readonly string[]): Readonly<{ bytes: number; files: number; partial: boolean }>;
/** 🧭️ Where the origin key of a worktree lies for a process with `environment`, as `machinePathV1` of the machine state spells it. */
export function meshIdentityPathV1(worktree?: string, environment?: Readonly<Record<string, string | undefined>>): string | undefined;
/** 🪪️ The places the origin key of a worktree is looked for, in order. */
export function meshIdentityPathsV1(worktree?: string, environment?: Readonly<Record<string, string | undefined>>): string[];
/** 🪪️ The private origin key of the fleet identity of a worktree (matching `expectedPublic` when given), or `undefined`. */
export function meshIdentityKeyV1(worktree?: string, environment?: Readonly<Record<string, string | undefined>>, expectedPublic?: string): string | undefined;
/** 🔬️ Why each roster entry is used or not: `revoked`, `stale`, `unsigned`, `no-origin-key`, `bad-signature` or `usable`. */
export function meshRosterVerdictsV1(roster: readonly MeshRowV1[], revocations: MeshRowV1, nowMs: number, policy?: MeshRowV1, originKeys?: Readonly<Record<string, string>>): Array<Readonly<{ originId: string; verdict: string }>>;
/** 🧮️ `reason count` words of the reasons, in order of first appearance. */
export function meshReasonSummaryV1(reasons: readonly string[]): string;
/** 🩻️ The typed notices that say why a machine is out of the mesh. */
export function meshDiagnosisV1(input: MeshRowV1): MeshRowV1[];
/** 📮️ The addresses a peer published in its store row, or `undefined`. */
export function meshStoreAddressesV1(storeRoot: string, originId: string, policy?: MeshRowV1): Readonly<{ observedAtMs: number; addresses: string[] }> | undefined;
/** 🔊️ The first bytes the listener of a port sends on loopback. */
export function meshLoopbackBannerV1(port: number, timeoutMs: number): Promise<string>;
/** 🔎️ The facts `meshEnrolPlanV1` plans from, read from this machine. */
export function meshEnrolFactsV1(input: MeshRowV1): MeshRowV1;
/** 🗺️ The reach matrix of `self` read from the store. */
export function meshReachReadV1(input: MeshRowV1): MeshRowV1[];
/** 🩹️ Installs what the gate closure lacks in a mesh directory from a source folder. */
export function meshClosureHealV1(input: Readonly<{ directory: string; source: string }>): Readonly<{ action: string; installed: string[] }>;
export { meshReachCauseV1, meshReachMatrixV1, meshAddressUnionV1, meshProbeNextV1, meshConnectTimeoutV1, meshEnrolPlanV1, meshBannerOkV1, meshSelfCheckStepV1, meshServicePriorityV1, meshEntryBodyV1, meshEntrySignV1, meshEntryVerifyV1, meshEntryAdmittedV1, meshClosureMissingPathsV1 } from "./🧭️reach/🟨️.d.mts";
/** 🧰️ The file name of the managed executable of `kind` for `platform`, `undefined` without a managed tool for it or without a `managed` block. */
export function meshManagedExecutableV1(policy: unknown, kind: string, platform: string): string | undefined;
/** 🚌️ The environment in which `systemctl --user` reaches the user manager of this account, `undefined` without a running user manager. */
export function meshUserBusEnvironmentV1(environment?: NodeJS.ProcessEnv, uid?: number, exists?: (path: string) => boolean): NodeJS.ProcessEnv | undefined;
