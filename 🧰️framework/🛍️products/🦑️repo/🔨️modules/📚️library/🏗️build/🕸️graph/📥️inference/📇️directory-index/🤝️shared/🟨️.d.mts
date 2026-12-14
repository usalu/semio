import type { DirectoryIndexV1 } from "../🟨️.mjs";
export type SharedDirectoryIndexV1 = Readonly<{ get(options?: { signal?: AbortSignal }): Promise<DirectoryIndexV1>; note(change: { paths: readonly string[]; gap?: boolean }): void; settled(): Promise<DirectoryIndexV1> | undefined; close(): void }>;
/** 🤝️ The one index of a slice that every consumer shares. */
export function sharedDirectoryIndexV1(options: { root: string; descend?: (path: string, name: string) => boolean; readDirectory?: (path: string) => Promise<readonly never[]>; progress?: (row: { phase: string; done: number; total: number }) => void | Promise<void> }): SharedDirectoryIndexV1;
