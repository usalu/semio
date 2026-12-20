export type EmergencyPolicyV1 = Readonly<{ critical: Readonly<{ maximumBytes: number; volumeBasisPoints: number; graceMilliseconds: number; waitMilliseconds: number; roots: readonly string[]; identities: readonly string[]; never: readonly string[]; foreign: readonly string[] }>; partitions: readonly Readonly<{ id: string; directory: readonly string[] }>[]; trees: readonly Readonly<{ id: string; root: string; directory: readonly string[] }>[]; nativeRoot: string; leaseDirectory: readonly string[]; leasePartitionDirectory: readonly string[]; leaseMountedDirectory: readonly string[]; leaseReceipt: string; leaseMountedBacking: string; leaseDirectoryBacking: string; leaseResourcePrefix: string; leaseQueueFreshMilliseconds: number; holdersMilliseconds: number; sizeMilliseconds: number; sizeKeptMilliseconds: number; worktreeCacheAgeMilliseconds: number; worktreeCacheMinimumBytes: number; buildOutputsAgeMilliseconds: number; buildViewsAgeMilliseconds: number; discoverMilliseconds: number; releaseCommands: readonly string[]; releaseMilliseconds: number; backingMinimumBytes: number; identityDigestCharacters: number }>;
export type EmergencyOpenV1 = Readonly<{ pid: number; command: string; fd?: string; path: string }>;
export type EmergencyItemV1 = Readonly<{ cancellable?: boolean; id: string; kind: "partition" | "retained" | "tree"; bytes: number; exists: boolean; mounted: boolean; holders: readonly number[] | null; leased: boolean | null }>;
export type EmergencyStepV1 = Readonly<{ cancel?: boolean; id: string; action: "keep" | "skip" | "retain" | "release" | "empty"; reason: string; immediate: boolean }>;
export type EmergencyPlanV1 = Readonly<{ active: boolean; items: readonly EmergencyStepV1[]; projectedFreeBytes: number | null }>;
export type EmergencyRowV1 = Readonly<{ id: string; kind: "partition" | "retained" | "tree"; state: string; bytes: number; freedBytes: number; key: string; params: Readonly<Record<string, string>>; sibling?: string; cancelled?: readonly Readonly<{ pid: number; command: string; bytes: number; free: string; critical: string }>[]; cwd?: Readonly<{ key: string; params: Readonly<Record<string, string>> }> }>;
export type EmergencyRequestV1 = Readonly<{ worktree: string; policy: EmergencyPolicyV1; prefix: string; floorBytes: number; targetBytes: number; nowMs: number; deadline: number; volumeBytes?: number | null; audit?: (row: Readonly<Record<string, unknown>>) => void; dryRun?: boolean; cancelled?: () => boolean }>;
export interface EmergencyPortsV1 {
  free(): number | null;
  fresh(): void;
  open(): readonly EmergencyOpenV1[] | null;
  mounts(): readonly Readonly<{ device: string; path: string }>[] | null;
  attachments(): readonly string[] | null;
  self: readonly number[];
  table(): readonly Readonly<{ pid: number; parent: number; command: string }>[] | null;
  wait(ms: number): void;
  alive(pid: number): boolean;
  signal(pid: number, name: string): boolean;
  umount(device: string): boolean;
  size(path: string, deadline: number): Readonly<{ bytes: number; files: number; partial: boolean }>;
  device(path: string): number | undefined;
  stamp(path: string): string;
  list(path: string): readonly import("node:fs").Dirent[];
  listKnown(path: string): readonly import("node:fs").Dirent[] | null;
  read(path: string): string;
  readKnown(path: string): string | null;
  mtime(path: string): number;
  realpath(path: string): string;
  exists(path: string): boolean;
  rename(from: string, to: string): void;
  empty(path: string, deadline: number, cancelled: () => boolean): Readonly<{ bytes: number; files: number; done: boolean }>;
  remove(path: string): boolean;
}
/** 🔎️ The open files of a `lsof -n -P -Fpcn` listing. */
export function emergencyParseOpenV1(text: string): EmergencyOpenV1[];
/** 👥️ The live processes that hold a file at or below one of the roots. */
export function emergencyHoldersV1(rows: readonly EmergencyOpenV1[], roots: readonly string[], self?: readonly number[], includeCwd?: boolean): number[];
/** 📍️ The processes that only have their working directory below the roots. */
export function emergencyCwdOnlyV1(rows: readonly EmergencyOpenV1[], roots: readonly string[], self?: readonly number[]): string[];
/** 🔒️ The lease database name of a resource. */
export function emergencyLeaseNameV1(resource: string): string;
/** 🧾️ The resource texts that start with a prefix inside the bytes of a lease database. */
export function emergencyResourcesV1(text: string, prefix: string): string[];
/** 🔒️ Whether a live lease covers a partition. */
export function emergencyLeaseLiveV1(directories: readonly string[], prefix: string, held: readonly string[], queued: readonly string[]): boolean;
/** 🚨️ The critical floor: the smaller of a byte limit and a share of the volume. */
export function emergencyCriticalFloorV1(critical: Pick<EmergencyPolicyV1["critical"], "maximumBytes" | "volumeBasisPoints">, volumeBytes: number | null | undefined): number;
/** 🔎️ The process table of a `ps` listing. */
export function emergencyParseTableV1(text: string): { pid: number; parent: number; command: string }[];
/** 🏷️ Whether a process is repository work that may be ended: `repo`, else the reason. */
export function emergencyClassifyV1(table: readonly Readonly<{ pid: number; parent: number; command: string }>[], pid: number, critical: EmergencyPolicyV1["critical"], workspace: string, self?: readonly number[]): "repo" | "foreign" | "protected" | "unknown";
/** 🧮️ The pure plan of the emergency tier. */
export function emergencyPlanV1(input: Readonly<{ freeBytes: number | null; floorBytes: number; targetBytes: number; critical?: boolean; items: readonly EmergencyItemV1[] }>): EmergencyPlanV1;
/** 🗂️ Whether a worktree cache entry goes below the hard floor. */
export function emergencyCacheVerdictV1(input: Readonly<{ active: boolean; bytes: number; ageMs: number; normalAgeMs: number }>, policy: Pick<EmergencyPolicyV1, "worktreeCacheAgeMilliseconds" | "worktreeCacheMinimumBytes">): "aged" | "emergency" | "kept";
/** 🏷️ The sibling name a partition is set aside under. */
export function emergencySiblingV1(directory: string, stamp: string, prefix: string, characters: number): string;
/** 🔌️ The real ports of this machine. */
export function emergencyPortsV1(policy: EmergencyPolicyV1, free: () => number | null, environment?: Record<string, string | undefined>): EmergencyPortsV1;
/** 🔌️ The lease databases held open and the fresh queues. */
export function emergencyLeasesV1(worktree: string, policy: EmergencyPolicyV1, ports: EmergencyPortsV1, nowMs: number): Readonly<{ held: string[]; queued: string[]; known: boolean }> | null;
/** 🚨️ Runs the emergency tier. */
export function emergencyCollectV1(request: EmergencyRequestV1, ports: EmergencyPortsV1, say?: (row: EmergencyRowV1) => void): Readonly<{ active: boolean; rows: readonly EmergencyRowV1[]; bytes: number; files: number; note?: string; projectedFreeBytes: number | null }>;
/** 🔓️ Releases the volume of a set-aside partition. */
export function emergencyReleaseV1(item: Readonly<{ path: string; names: readonly string[] }>, destination: string, mounts: readonly Readonly<{ device: string; path: string }>[] | null, ports: EmergencyPortsV1, policy: EmergencyPolicyV1, deadline: number): boolean;
