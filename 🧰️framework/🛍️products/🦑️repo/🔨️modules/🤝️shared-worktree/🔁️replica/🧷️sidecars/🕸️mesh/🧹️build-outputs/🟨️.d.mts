export type BuildOutputsPolicyV1 = Readonly<{ ageMilliseconds: number; logBytes: number; logNames: readonly string[]; imageNames?: readonly string[]; budgetBytes?: number; budgetAgeMilliseconds?: number; names: readonly string[]; besideManifest: readonly Readonly<{ name: string; manifest: string }>[]; nested: readonly (readonly string[])[]; pruned: readonly string[]; generatedNames: readonly string[]; discoverMilliseconds: number; sizeMilliseconds: number; collectMilliseconds: number; maximumRows: number }>;
export type BuildOutputCandidateV1 = Readonly<{ rel: string; path: string; kind: "directory" | "log" | "image"; local: boolean }>;
export type BuildOutputRowV1 = Readonly<{ rel: string; kind: "directory" | "log" | "image"; bytes: number; files: number; state: "removed" | "would-remove" | "kept" | "failed"; reason?: string; holders?: readonly number[]; error?: string }>;
export type BuildOutputsSpawnV1 = (program: string, args: readonly string[], options?: Readonly<Record<string, unknown>>) => Readonly<{ status: number | null; stdout?: string; error?: Error }>;
/** 🔌️ The facts about the machine that the decision needs; each answers `null` when it cannot tell. */
export interface BuildOutputsPortsV1 {
  ignored(rows: readonly Readonly<{ rel: string; kind: "directory" | "log" | "image" }>[]): ReadonlySet<string> | null;
  tracked(rels: readonly string[]): ReadonlySet<string> | null;
  open(paths: readonly string[]): ReadonlyMap<string, readonly number[]> | null;
  remove(path: string): void;
  tryRemove?(path: string): number;
  /** 💽️ Whether a disk image is mounted (`attached`), not (`detached`) or the machine cannot tell (`null`). */
  attachment?(path: string): "attached" | "detached" | null;
  /** 🔓️ Lets go of a mounted disk image (plain detach, only when no process has a file open on it; with `dryRun` only asks); `null` when it is released, else the reason it stays. */
  release?(path: string, dryRun?: boolean): string | null;
}
/** 🏷️ Tells whether a name is a ticket output folder. */
export function buildOutputsLocalNameV1(name: string, policy: BuildOutputsPolicyV1): boolean;
/** 🔎️ Walks the worktree for candidates, bounded by a deadline. */
export function buildOutputsDiscoverV1(worktree: string, policy: BuildOutputsPolicyV1, options?: Readonly<{ deadline?: number; cancelled?: () => boolean }>): Readonly<{ rows: readonly BuildOutputCandidateV1[]; partial: boolean }>;
/** 🙈️ The paths that the root `.gitignore` alone ignores. */
export function buildOutputsGitIgnoredV1(worktree: string, rels: readonly string[], spawn?: BuildOutputsSpawnV1): Set<string> | null;
/** 🏷️ The paths below which git tracks a file. */
export function buildOutputsGitTrackedV1(worktree: string, rels: readonly string[], spawn?: BuildOutputsSpawnV1): Set<string> | null;
/** 🕵️ The processes that hold each path, or `null` when the machine cannot tell. */
export function buildOutputsHoldersV1(paths: readonly string[], platform?: string, spawn?: BuildOutputsSpawnV1, timeout?: number): Map<string, number[]> | null;
/** 🪤️ Removes a tree by trying: every unheld path goes, every held path stays; returns the count of paths that stayed. */
export function buildOutputsTryRemoveV1(path: string, io?: Readonly<Record<string, unknown>>, deadline?: number): number;
/** 🔌️ The ports of a real machine. */
export function buildOutputsPortsV1(worktree: string, options?: Readonly<{ platform?: string; spawn?: BuildOutputsSpawnV1 }>): BuildOutputsPortsV1;
/** 📏️ The disk use of a tree or file. */
export function buildOutputsSizeV1(path: string, deadline?: number): Readonly<{ bytes: number; files: number; partial: boolean }>;
/** ⏱️ Whether anything inside the path was written after the cutoff. */
export function buildOutputsTouchedV1(path: string, cutoffMs: number, deadline?: number): boolean;
/** 📍️ The candidates the replica boundary allows. */
export function buildOutputsListV1(worktree: string, policy: BuildOutputsPolicyV1, ports: Pick<BuildOutputsPortsV1, "ignored" | "tracked">, options?: Readonly<{ deadline?: number; cancelled?: () => boolean }>): Readonly<{ rows: readonly BuildOutputCandidateV1[]; excluded: readonly Readonly<{ rel: string; kind: "directory" | "log" | "image"; reason: "replicated" | "tracked" }>[]; partial: boolean; unverified: boolean }>;
/** 🧹️ Removes or lists the eligible build outputs that are old enough and unheld. */
export function buildOutputsCollectV1(worktree: string, policy: BuildOutputsPolicyV1, nowMs: number, ports: BuildOutputsPortsV1, options: Readonly<{ eligible: readonly BuildOutputCandidateV1[]; dryRun?: boolean; pressure?: boolean; until?: () => boolean; cancelled?: () => boolean; deadline?: number; progress?: (event: Readonly<{ done: number; total: number; row: BuildOutputRowV1 }>) => void }>): Readonly<{ bytes: number; files: number; rows: BuildOutputRowV1[]; note?: string }>;
