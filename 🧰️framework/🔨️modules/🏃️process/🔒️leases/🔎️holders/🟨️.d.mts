/** 🔎️ The open files of a `lsof -n -P -Fpcn` listing. */
export function parseOpenFilesV1(text: string): EmergencyOpenV1[];
/** 👥️ The live processes that hold a file at or below one of the roots. */
export function openHoldersV1(rows: readonly EmergencyOpenV1[], roots: readonly string[], self?: readonly number[], includeCwd?: boolean): number[];
/** 📍️ The processes that only have their working directory below the roots. */
export function cwdOnlyHoldersV1(rows: readonly EmergencyOpenV1[], roots: readonly string[], self?: readonly number[]): string[];
/** 🔒️ The lease database name of a resource. */
export function leaseDatabaseNameV1(resource: string): string;
/** 🧾️ The resource texts that start with a prefix inside the bytes of a lease database. */
export function leaseResourcesV1(text: string, prefix: string): string[];
/** 🔒️ Whether a live lease covers a partition. */
export function leaseLiveV1(directories: readonly string[], prefix: string, held: readonly string[], queued: readonly string[]): boolean;
/** 🔌️ The lease databases held open and the fresh queues. */
export function heldLeasesV1(worktree: string, policy: EmergencyPolicyV1, ports: EmergencyPortsV1, nowMs: number): Readonly<{ held: string[]; queued: string[]; known: boolean }> | null;
/** ⚙️ The declared rules of the question whether somebody works in a partition. */
export const PARTITION_USE_POLICY_V1: Readonly<{ version: 1; timeoutMilliseconds: number; lockSuffix: string; lockRecord: string; nativeRoot: string; leaseDirectory: readonly string[]; leasePartitionDirectory: readonly string[]; leaseMountedDirectory: readonly string[]; leaseMountedBacking: string; leaseDirectoryBacking: string; leaseReceipt: string; leaseResourcePrefix: string; leaseQueueFreshMilliseconds: number; quietMilliseconds: number; bookkeepingFiles: readonly string[]; ignoredEntries: readonly string[]; backingFile: string; mountFolder: string }>;
/** 👥️ One holder of a partition: how it holds it, through which path and, where known, which process. */
export type PartitionHolderV1 = Readonly<{ by: "open-file" | "working-directory" | "lock" | "lease" | "recent-write"; path: string; pid?: number; command?: string; ageMs?: number }>;
/** ⚖️ The answer: nobody, somebody with names, or not known. */
export type PartitionUseV1 = Readonly<{ state: "free" }> | Readonly<{ state: "in-use"; holders: readonly PartitionHolderV1[] }> | Readonly<{ state: "unknown"; reason: string }>;
/** ✍️ What the walk for a recent write found. */
export type FreshWriteV1 = Readonly<{ quiet?: true; cut?: true; path?: string; ageMs?: number }>;
/** ✍️ Whether a file below one of `paths` was written after `sinceMs`, without it within `quietMs`. */
export function freshWriteV1(paths: readonly string[], options: Readonly<{ quietMs: number; sinceMs?: number; deadline: number; now?: () => number; policy?: typeof PARTITION_USE_POLICY_V1 }>): FreshWriteV1;
/** 🔌️ What the machine is asked. */
export type PartitionPortsV1 = Readonly<{ platform: string; now(): number; alive(pid: number): boolean; open(timeoutMs: number): Readonly<{ rows?: readonly Readonly<{ pid: number; command: string; fd: string; path: string }>[]; fault?: string }>; realpath(path: string): string | undefined; lockRecord(path: string): Readonly<{ pid: number }> | "unreadable" | undefined; written(paths: readonly string[], quietMs: number, deadline: number, sinceMs?: number): FreshWriteV1; leases(worktree: string, rows: readonly unknown[], now: number): Readonly<{ held: readonly string[]; queued: readonly string[]; owners: readonly Readonly<{ resource: string; pid: number; command: string }>[] }> | null }>;
/** 🔌️ The real ports. */
export const systemPartitionPortsV1: PartitionPortsV1;
/** 🧑‍🔧️ Whether somebody works in a partition; never `free` on an error, a time-out or Windows. */
export function partitionUseV1(request: Readonly<{ paths: readonly string[]; self?: readonly number[]; timeoutMs?: number; quietMs?: number; writesSinceMs?: number }>, ports?: PartitionPortsV1): PartitionUseV1;
