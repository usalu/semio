/** 🗣️ A bilingual text. */
export type StorageTextV1 = Readonly<{en: string; de: string}>;
/** 🗂️ One category of repository storage. */
export type StorageCategoryV1 = Readonly<{id: string; kind: "cache" | "source" | "state"; bytes: number; files: number; clearable: string | null; label: StorageTextV1}>;
/** 📦️ One `.cache/b/*` partition against its capacity. */
export type StoragePartitionV1 = Readonly<{id: string; path: string; bytes: number; limitBytes: number | null}>;
/** 🔌️ One plugin below ✏️s/🔌️plugins. */
export type StoragePluginV1 = Readonly<{id: string; bytes: number; exclusiveDependencyBytes: number; lastUsedMs: number | null; held: boolean; unused: boolean}>;
/** 📊️ The storage snapshot of `🧬️storage.json`. */
export type StorageV1 = Readonly<{version: 1; observedAtMs: number; totalBytes: number; cacheBytes: number; sourceBytes: number; stateBytes: number; partial: boolean; categories: readonly StorageCategoryV1[]; partitions: readonly StoragePartitionV1[]; plugins: readonly StoragePluginV1[]}>;
/** 🎯️ One clear target. */
export type StorageTargetV1 = Readonly<{id: string; label: StorageTextV1; description: StorageTextV1; mechanism: Readonly<{kind: "mesh-collect"; category: string} | {kind: "cache-gc"; areas: readonly string[] | null}>}>;
/** 🧰️ The inputs of a read, plan or clear; every field has a machine default. */
export type StorageContextV1 = Readonly<{worktree?: string; meshDirectory?: string; signal?: AbortSignal; budgetMs?: number; environment?: Readonly<Record<string, string | undefined>>; nowMs?: number; repo?: readonly string[]; scope?: string; timeoutMs?: number; progress?: (message: StorageTextV1) => void}>;
/** 🔭️ The dry run of one clear. */
export type StoragePlanV1 = Readonly<{target: string; bytes: number; exact: boolean; partial?: boolean; scope?: string; scopes?: readonly string[]; rows?: readonly Readonly<Record<string, unknown>>[]; keys?: readonly string[]; unboundScopes?: readonly string[]; lines?: readonly string[]; cancelled?: boolean; refused?: string; notice?: StorageTextV1}>;
/** 🧹️ The outcome of one clear. */
export type StorageClearV1 = Readonly<{target: string; freedBytes: number; volumeDeltaBytes: number | null; cancelled: boolean; log: readonly StorageTextV1[]; exitCode?: number | null; steps?: readonly Readonly<Record<string, unknown>>[]}>;
/** 🌐️ The fleet projection per origin. */
export type FleetStorageV1 = Readonly<{machines: Readonly<Record<string, Readonly<{atMs: number; storage: Readonly<{totalBytes: number; cacheBytes: number}>; disk?: Readonly<{freeBytes: number; totalBytes: number}>}>>>}>;

/** 🗂️ The census categories and how they fold into cache, source and state. */
export const storageCategoriesV1: Readonly<Record<string, Readonly<{kind: "cache" | "source" | "state"; clearable: string | null; minus?: readonly string[]; label: StorageTextV1}>>>;
/** 🎯️ The closed catalogue of clear targets. */
export const storageTargetsV1: readonly StorageTargetV1[];
/** 📊️ Reads the storage of the repository of this machine. */
/** ⏳️ The rules of the plugin list. */
export const storagePolicyV1: Readonly<{unusedDays: number}>;
/** 🔌️ The plugins with their rebuildable caches, exclusive dependencies, last use and held and unused flags. */
export function readPluginStorageV1(context?: StorageContextV1): Promise<Readonly<{plugins: readonly StoragePluginV1[]; partial: boolean}>>;
export function readStorageV1(context?: StorageContextV1): Promise<StorageV1>;
/** 🔭️ Plans one clear without removing anything. */
export function planClearV1(target: string | StorageTargetV1, context?: StorageContextV1): Promise<StoragePlanV1>;
/** 🧹️ Clears one target through its existing mechanism. */
export function clearV1(target: string | StorageTargetV1, context?: StorageContextV1): Promise<StorageClearV1>;
/** 🌐️ The full per-origin breakdown of the published partitions. */
export function readFleetStorageDetailV1(input: Readonly<{storeRoot: string; nowMs?: number}>): Readonly<{machines: Readonly<Record<string, Readonly<{atMs: number; ageMs: number; partial: boolean; storage: Readonly<{totalBytes: number; cacheBytes: number; stateBytes: number; sourceBytes: number}>; disk?: Readonly<{freeBytes: number; totalBytes: number}>}>>>}>;
/** 🌐️ The fleet projection per origin. */
export function readFleetStorageV1(input: Readonly<{storeRoot: string; nowMs?: number}>): FleetStorageV1;
