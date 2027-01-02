export type LostPolicyV1 = Readonly<{ directory: string; maximumPathCharacters: number; protected: readonly string[]; samples: number; maximumDirectories: number; maximumListedEntries: number; maximumDirectoryEntries: number; maximumPaths: number; maximumReadPaths: number; maximumReadFileBytes: number; maximumReadTotalBytes: number; readIgnored: readonly string[]; stampPattern: string; maximumInputBytes: number; rounds: LostRoundsPolicyV1; legacy: LostLegacyPolicyV1; layout: LostLayoutV1 }>;
export type LostLegacyPolicyV1 = Readonly<{ maximumNameCharacters: number; defaultPage: number; maximumPage: number; maximumTreeFiles: number; maximumTreeDepth: number }>;
export type LostRoundsPolicyV1 = Readonly<{ folderPattern: string; defaultPage: number; maximumPage: number; maximumManifestBytes: number }>;
export type LostLayoutV1 = Readonly<{ digestCharacters: number; maximumNameCharacters: number; manifestName: string; reservedPrefix: string; zeroMilliseconds: string; origin: string }>;
export type LostPathRefusalV1 = "empty" | "too-long" | "absolute" | "separator" | "traversal" | "protected";
export type LostEntryV1 = readonly [name: string, kind: "d" | "f" | "l" | "o", bytes: number, mtimeMs: number];
export type LostListRowV1 = Readonly<{ dir: string; entries: readonly LostEntryV1[] }> | Readonly<{ dir: string; error: string }>;
export type LostListV1 = Readonly<{ version: 1; rows: readonly LostListRowV1[]; rest: readonly string[]; entries: number; truncated: readonly string[] }>;
export type LostSweepRowV1 = Readonly<{ path: string; bytes?: number; mtimeMs?: number }>;
export type LostSweepV1 = Readonly<{ version: 1; stamp: string; directory: string; moved: number; bytes: number; missing: number; changed: number; exists: number; live: number; refused: number; failed: number; samples: Readonly<{ refused: readonly { path: string; reason: string }[]; failed: readonly { path: string; reason: string }[] }> }>;
export type LostReadEntryV1 = string | Readonly<{ path: string; offset: number; length: number }>;
export type LostReadRowV1 = Readonly<{ path: string; offset?: number; length?: number; end?: true; bytes: number; mtimeMs: number; sha256: string; base64?: string }> | Readonly<{ path: string; error: string }>;
export type LostReadV1 = Readonly<{ version: 1; digests?: true; rows: readonly LostReadRowV1[]; rest: readonly LostReadEntryV1[]; bytes: number }>;
/** 🧺️ The disk facts of the two verbs; each defaults to the file system. */
export interface LostPortsV1 { lstat(path: string): import("node:fs").Stats; readdir(path: string): import("node:fs").Dirent[]; exists(path: string): boolean; mkdirs(path: string): void; rename(from: string, to: string): void; copy(from: string, to: string, link: boolean): void; remove(path: string): void; write(path: string, text: string): void; digest(path: string): string; read(path: string): Buffer; real(path: string): string; git(args: readonly string[]): Readonly<{ status: number | null; stdout: Buffer }>; tracked(worktree: string, git?: (args: readonly string[]) => Readonly<{ status: number | null; stdout: Buffer }>): ReadonlySet<string> | null; open(path: string): number; fstat(fd: number): import("node:fs").Stats; readAt(fd: number, buffer: Buffer, position: number): number; close(fd: number): void; cancelled(): boolean }
export type LostSweepPortsV1 = Partial<LostPortsV1>;
/** 🧭️ Why a worktree-relative path is refused, `null` when it is acceptable. */
export function lostPathVerdictV1(path: unknown, policy: LostPolicyV1, root?: boolean, reading?: boolean): LostPathRefusalV1 | null;
export function lostReadableV1(path: string, policy: Readonly<{ readable?: readonly string[] }>): string | null;
/** 🔗️ Why a directory path below the worktree cannot be used, `null` when every part is a plain directory. */
export function lostWalkV1(worktree: string, parts: readonly string[], ports?: LostPortsV1): "missing" | "link" | "not-directory" | "error" | null;
/** 📂️ The children of the named directories, bounded and resumable through `rest`. */
export function lostListV1(worktree: string, dirs: readonly string[], policy: LostPolicyV1, ports?: LostPortsV1): LostListV1;
/** 🗃️ The folder and file name below the lost directory that keep `path` for the sweep `stamp`. */
export function lostPlaceV1(stamp: string, path: string, layout: LostLayoutV1): Readonly<{ folder: string; name: string }>;
/** 🧺️ Moves the named files into the bounded layout `.cache/f/lost/<ms>-<digest>/<name>`, never one the live source tracks (`live`). */
export function lostSweepV1(worktree: string, stamp: string, rows: readonly LostSweepRowV1[], policy: LostPolicyV1, ports?: LostSweepPortsV1): LostSweepV1;
/** 📖️ Reads the named files whole, or parts of larger ones, or with `digests` their sha256 alone, read-only and bounded per call, per file and in all; `rest` names the entries left for the next call. */
export function lostReadV1(worktree: string, paths: readonly LostReadEntryV1[], policy: LostPolicyV1, ports?: Partial<LostPortsV1>, digests?: boolean): LostReadV1;
/** 📥️ Reads a stream whole as JSON up to a byte bound. */
export function lostReadJsonV1(stream: AsyncIterable<Buffer>, maximumBytes: number): Promise<Record<string, unknown>>;
export type LostRoundErrorV1 = "not-directory" | "manifest-missing" | "manifest-invalid" | "not-file";
export type LostManifestV1 = Readonly<{ version: 1; path: string; hlc: string; origin: string; name: string; bytes: number; sha256: string }>;
export type LostRoundCheckV1 = Readonly<{ writtenMs?: number; record?: LostManifestV1; bytes?: number; error?: LostRoundErrorV1 }>;
export type LostRoundRowV1 = Readonly<{ round: string; eventMs: number; writtenMs: number | null; path: string; reason: "sweep" | "set-aside"; origin: string; name: string; bytes: number; sha256: string }> | Readonly<{ round: string; eventMs: number; writtenMs: number | null; error: LostRoundErrorV1; path?: string }>;
export type LostRoundsV1 = Readonly<{ version: 1; rows: readonly LostRoundRowV1[]; next: string | null; error?: string }>;
export type LostRoundReadRowV1 = Readonly<{ round: string; path: string; name: string; bytes: number; mtimeMs: number; sha256: string; verified: boolean; base64: string }> | Readonly<{ round: string; error: string }>;
export type LostRoundReadV1 = Readonly<{ version: 1; rows: readonly LostRoundReadRowV1[]; rest: readonly string[]; bytes: number }>;
/** 🗂️ Why a round folder is unusable, else its manifest and the size of the kept file. */
export function lostRoundCheckV1(base: string, name: string, policy: Pick<LostPolicyV1, "rounds"> & { layout: Pick<LostLayoutV1, "manifestName"> }, ports?: LostPortsV1): LostRoundCheckV1;
/** 🗃️ The rounds below the lost directory, read-only, paged by round name. */
export function lostRoundsV1(worktree: string, request: Readonly<{ sinceMs?: number; after?: string; limit?: number }>, policy: LostPolicyV1, ports?: LostPortsV1): LostRoundsV1;
/** 📖️ The bytes of named rounds, read-only, within the limits of `lostReadV1`. */
export function lostRoundReadV1(worktree: string, names: readonly string[], policy: LostPolicyV1, ports?: LostPortsV1): LostRoundReadV1;
export type LostEntryRowV1 = Readonly<{ entry: string; kind: "d" | "f" | "l" | "o"; writtenMs: number; bytes: number | null }>;
export type LostEntriesV1 = Readonly<{ version: 1; rows: readonly LostEntryRowV1[]; next: string | null; error?: string }>;
export type LostTreeRowV1 = Readonly<{ path: string; kind: "f" | "l" | "o"; bytes: number | null; mtimeMs: number }>;
export type LostTreeV1 = Readonly<{ version: 1; entry: string; rows: readonly LostTreeRowV1[]; truncated: boolean; error?: string }>;
export type LostFileRequestV1 = Readonly<{ entry: string; path?: string }>;
export type LostFileRowV1 = Readonly<{ entry: string; path: string; bytes: number; mtimeMs: number; sha256: string; base64: string }> | Readonly<{ entry: string; path: string; error: string }>;
export type LostFilesV1 = Readonly<{ version: 1; rows: readonly LostFileRowV1[]; rest: readonly { entry: string; path: string }[]; bytes: number }>;
/** 🏷️ Whether a name of the lost directory is a safe single path part that is no round. */
export function lostLegacyNameV1(name: unknown, policy: Pick<LostPolicyV1, "legacy" | "rounds"> & { layout: Pick<LostLayoutV1, "manifestName"> }): boolean;
/** 🗂️ The children of the lost directory that are no rounds, read-only, paged by name. */
export function lostEntriesV1(worktree: string, request: Readonly<{ sinceMs?: number; after?: string; limit?: number }>, policy: LostPolicyV1, ports?: LostPortsV1): LostEntriesV1;
/** 🌳️ The files below one such child, bounded, links listed and never entered. */
export function lostTreeV1(worktree: string, entry: unknown, policy: LostPolicyV1, ports?: LostPortsV1): LostTreeV1;
/** 📖️ The bytes of named files of such children, read-only, within the limits of `lostReadV1`. */
export function lostFilesReadV1(worktree: string, requests: readonly LostFileRequestV1[], policy: LostPolicyV1, ports?: LostPortsV1): LostFilesV1;
