export type LostPolicyV1 = Readonly<{ directory: string; maximumPathCharacters: number; protected: readonly string[]; samples: number; maximumDirectories: number; maximumListedEntries: number; maximumDirectoryEntries: number; maximumPaths: number; maximumReadPaths: number; maximumReadFileBytes: number; maximumReadTotalBytes: number; readIgnored: readonly string[]; stampPattern: string; maximumInputBytes: number; layout: LostLayoutV1 }>;
export type LostLayoutV1 = Readonly<{ digestCharacters: number; maximumNameCharacters: number; manifestName: string; reservedPrefix: string; zeroMilliseconds: string; origin: string }>;
export type LostPathRefusalV1 = "empty" | "too-long" | "absolute" | "separator" | "traversal" | "protected";
export type LostEntryV1 = readonly [name: string, kind: "d" | "f" | "l" | "o", bytes: number, mtimeMs: number];
export type LostListRowV1 = Readonly<{ dir: string; entries: readonly LostEntryV1[] }> | Readonly<{ dir: string; error: string }>;
export type LostListV1 = Readonly<{ version: 1; rows: readonly LostListRowV1[]; rest: readonly string[]; entries: number; truncated: readonly string[] }>;
export type LostSweepRowV1 = Readonly<{ path: string; bytes?: number; mtimeMs?: number }>;
export type LostSweepV1 = Readonly<{ version: 1; stamp: string; directory: string; moved: number; bytes: number; missing: number; changed: number; exists: number; live: number; refused: number; failed: number; samples: Readonly<{ refused: readonly { path: string; reason: string }[]; failed: readonly { path: string; reason: string }[] }> }>;
export type LostReadRowV1 = Readonly<{ path: string; bytes: number; mtimeMs: number; sha256: string; base64: string }> | Readonly<{ path: string; error: string }>;
export type LostReadV1 = Readonly<{ version: 1; rows: readonly LostReadRowV1[]; rest: readonly string[]; bytes: number }>;
/** 🧺️ The disk facts of the two verbs; each defaults to the file system. */
export interface LostPortsV1 { lstat(path: string): import("node:fs").Stats; readdir(path: string): import("node:fs").Dirent[]; exists(path: string): boolean; mkdirs(path: string): void; rename(from: string, to: string): void; copy(from: string, to: string, link: boolean): void; remove(path: string): void; write(path: string, text: string): void; digest(path: string): string; read(path: string): Buffer; real(path: string): string; tracked(worktree: string): ReadonlySet<string> | null }
export type LostSweepPortsV1 = Partial<LostPortsV1>;
/** 🧭️ Why a worktree-relative path is refused, `null` when it is acceptable. */
export function lostPathVerdictV1(path: unknown, policy: LostPolicyV1, root?: boolean): LostPathRefusalV1 | null;
/** 🔗️ Why a directory path below the worktree cannot be used, `null` when every part is a plain directory. */
export function lostWalkV1(worktree: string, parts: readonly string[], ports?: LostPortsV1): "missing" | "link" | "not-directory" | "error" | null;
/** 📂️ The children of the named directories, bounded and resumable through `rest`. */
export function lostListV1(worktree: string, dirs: readonly string[], policy: LostPolicyV1, ports?: LostPortsV1): LostListV1;
/** 🗃️ The folder and file name below the lost directory that keep `path` for the sweep `stamp`. */
export function lostPlaceV1(stamp: string, path: string, layout: LostLayoutV1): Readonly<{ folder: string; name: string }>;
/** 🧺️ Moves the named files into the bounded layout `.cache/f/lost/<ms>-<digest>/<name>`, never one the live source tracks (`live`). */
export function lostSweepV1(worktree: string, stamp: string, rows: readonly LostSweepRowV1[], policy: LostPolicyV1, ports?: LostSweepPortsV1): LostSweepV1;
/** 📖️ Reads the named files whole and read-only, bounded per call, per file and in all; `rest` names the paths left for the next call. */
export function lostReadV1(worktree: string, paths: readonly string[], policy: LostPolicyV1, ports?: LostPortsV1): LostReadV1;
/** 📥️ Reads a stream whole as JSON up to a byte bound. */
export function lostReadJsonV1(stream: AsyncIterable<Buffer>, maximumBytes: number): Promise<Record<string, unknown>>;
