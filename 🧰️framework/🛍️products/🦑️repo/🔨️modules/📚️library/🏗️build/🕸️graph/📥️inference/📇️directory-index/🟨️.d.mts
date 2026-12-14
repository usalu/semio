export type DirectoryEntryV1 = Readonly<{ n: string; k: "d" | "f" | "l" | "o" }>;
export type DirectoryIndexV1 = Readonly<{ root: string; descend: (path: string, name: string) => boolean; directoryCount: number; reads: number }>;
type Ports = { readDirectory?: (path: string) => Promise<readonly { name: string; isDirectory(): boolean; isFile(): boolean; isSymbolicLink(): boolean }[]>; signal?: AbortSignal; progress?: (row: { phase: string; done: number; total: number }) => void | Promise<void> };
/** 📇️ Builds the index of a slice by one full walk. */
export function buildDirectoryIndexV1(options: Ports & { root: string; descend?: (path: string, name: string) => boolean }): Promise<DirectoryIndexV1>;
/** 📇️ The entries of one directory of the index. */
export function entriesOfV1(index: DirectoryIndexV1, directory: string): readonly DirectoryEntryV1[] | undefined;
/** 📇️ Visits every entry of the index in path order. */
export function walkDirectoryIndexV1(index: DirectoryIndexV1, visit: (path: string, kind: string, name: string) => boolean | void): void;
/** 📇️ A new index after a change feed. */
export function refreshDirectoryIndexV1(index: DirectoryIndexV1, change: { paths: readonly string[]; gap?: boolean }, ports?: Ports): Promise<DirectoryIndexV1>;
/** 📇️ Every indexed directory as a relative path. */
export function directoryPathsV1(index: DirectoryIndexV1): string[];
