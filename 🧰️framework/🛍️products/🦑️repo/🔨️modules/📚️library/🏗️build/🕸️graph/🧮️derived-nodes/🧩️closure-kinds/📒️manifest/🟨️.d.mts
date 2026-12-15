/** 📒️ Creates the settle manifest: for every closure its answer digest, canonical answer, support length and the set of its parts as a bitset over part numbers; the inverted index of the parts (by path, directory, volatility and outside rows) that tells which parts a dirty set can move; and the marks of the index the closures were published in. It is read once per process and answers a round without reading a record of a closure or a part. */
export function createManifestV1(): {
    partNames: any[];
    partNo: Map<any, any>;
    indexed: Set<any>;
    entries: Map<any, any>;
    marks: Map<any, any>;
    paths: Map<any, any>;
    dirs: Map<any, any>;
    volatile: Set<any>;
    outside: Map<any, any>;
    revs: Map<any, any>;
    saved: Map<any, any>;
    fullAt: number;
};
/** 🧭️ Whether two part sets share a part. */
export function intersectsV1(left: any, right: any): boolean;
/** 🧭️ Registers what can move one part (its full summary) in the inverted index, once. */
export function indexPartV1(book: any, id: any, meta: any): void;
/** ✍️ Records the answer of one closure.
 * @param {*} book
 * @param {string} name
 * @param {{digest:string;fact:string;length:number;ids:readonly string[];vouch?:unknown}} entry */
export function recordEntryV1(book: any, name: string, { digest, fact, length, ids, vouch }: {
    digest: string;
    fact: string;
    length: number;
    ids: readonly string[];
    vouch?: unknown;
}): void;
/** 🗑️ Forgets the answer of one closure; whether there was one. */
export function forgetEntryV1(book: any, name: any): boolean;
/** 📚️ The sorted part ids of one closure entry. */
export function partIdsOfV1(book: any, entry: any): any[];
/** 🔑️ The keys of an index (paths or directories) a dirty set names: the names in the set and every key below a changed subtree root. */
export function reachedKeysV1(index: any, names: any, subtrees: any): Set<any>;
/**
 * 🎯️ The parts a dirty set can move, as a bitset: exactly the parts `rowTouchedV1` would call touched (volatile, named files, named directories, everything below a changed subtree, anything behind an `excluded` predicate), plus the parts of every outside row that no longer holds (`verifyOutside(rows)` returns the rows that failed; the journal never watches them, so they are checked every round, once each).
 * @param {ReturnType<typeof createManifestV1>} book
 * @param {{paths:ReadonlySet<string>;directories:ReadonlySet<string>;subtrees?:ReadonlySet<string>;excluded?:(path:string)=>boolean}} summary
 * @param {(rows:unknown[])=>Promise<unknown[]>} verifyOutside
 */
export function affectedPartsV1(book: ReturnType<typeof createManifestV1>, summary: {
    paths: ReadonlySet<string>;
    directories: ReadonlySet<string>;
    subtrees?: ReadonlySet<string>;
    excluded?: (path: string) => boolean;
}, verifyOutside: (rows: unknown[]) => Promise<unknown[]>): Promise<Uint32Array<ArrayBuffer>>;
/**
 * 💾️ Plans one save of the manifest (every shard again when the last full write is a day old, so no shard outlives the retention of the node store unseen): the shards whose content changed since they were loaded or saved (`writes`, each under a subject that names its digest, so a reader of the previous head still finds the previous shard) and the head that lists every shard with its digest and seals the whole (`head`). A shard is serialized only when something touched it, and written only when its digest differs from the saved one. `commit()` tells the book what is durable; the caller writes the shards first and the head last.
 * @param {ReturnType<typeof createManifestV1>} book
 */
export function planSaveV1(book: ReturnType<typeof createManifestV1>, everything?: boolean, now?: number): {
    head: {
        version: number;
        at: number;
        parts: any[];
        indexed: any[];
        marks: [any, any][];
        volatile: any[];
        outside: any[][];
        shards: any[][];
    };
    writes: any[][];
    commit(): void;
};
/** 💾️ The persisted form of the whole manifest as one value (the head and every shard by subject), for tests and tools. */
export function writeManifestV1(book: any): {
    head: {
        version: number;
        at: number;
        parts: any[];
        indexed: any[];
        marks: [any, any][];
        volatile: any[];
        outside: any[][];
        shards: any[][];
    };
    shards: any;
};
/** 💾️ The manifest of a persisted form: a form of another version, of an inconsistent shape, with a missing shard or whose head or any shard does not match its digest is a miss (an empty manifest), never trusted. */
export function readManifestV1(bundle: any): {
    partNames: any[];
    partNo: Map<any, any>;
    indexed: Set<any>;
    entries: Map<any, any>;
    marks: Map<any, any>;
    paths: Map<any, any>;
    dirs: Map<any, any>;
    volatile: Set<any>;
    outside: Map<any, any>;
    revs: Map<any, any>;
    saved: Map<any, any>;
    fullAt: number;
};
/** 💾️ Loads the manifest through `read(subject)` (the head is subject `all`): the head first, then its shards in parallel; anything missing or damaged is a miss.
 * @param {(subject:string)=>Promise<*>} read */
export function loadManifestV1(read: (subject: string) => Promise<any>): Promise<{
    partNames: any[];
    partNo: Map<any, any>;
    indexed: Set<any>;
    entries: Map<any, any>;
    marks: Map<any, any>;
    paths: Map<any, any>;
    dirs: Map<any, any>;
    volatile: Set<any>;
    outside: Map<any, any>;
    revs: Map<any, any>;
    saved: Map<any, any>;
    fullAt: number;
}>;
/**
 * 🧾️ The vouches of closures against one dirty set. The journal names what changed since the generation, not since the last verification, so every start over the same edits would verify the same closures again. A vouch says: the files and directories of the dirty set that the parts of this closure read had exactly these stamps when the closure was last verified. A closure whose recomputed vouch equals the recorded one reads the same bytes, so its recorded answer holds and nothing is checked or walked. The paths the journal does not watch (`excluded`: install trees, build outputs, caches) cannot be named by any dirty set, so every one of them that a part reads is stamped the same way, cheaply (`stamp(name, true)`: size, times and inode, never the bytes): before this, one install tree read by 7300 of 7470 closures made every closure of every start take the slow path. A part that a volatile row or an outside row that fails can move is never vouched for; a stamp that changed while the run verified is never vouched for.
 * `book()` is the manifest, `stamp(name, cheap)` the stamp of a workspace-relative name (cheap for a path below an unwatched region).
 * @param {{book:()=>ReturnType<typeof createManifestV1>;summary:{paths:ReadonlySet<string>;directories:ReadonlySet<string>;subtrees?:ReadonlySet<string>;excluded?:(path:string)=>boolean};stamp:(name:string,cheap?:boolean)=>Promise<string|undefined>;concurrency?:number;signal?:AbortSignal}} input
 */
export function createVouchV1({ book, summary, stamp, concurrency, signal }: {
    book: () => ReturnType<typeof createManifestV1>;
    summary: {
        paths: ReadonlySet<string>;
        directories: ReadonlySet<string>;
        subtrees?: ReadonlySet<string>;
        excluded?: (path: string) => boolean;
    };
    stamp: (name: string, cheap?: boolean) => Promise<string | undefined>;
    concurrency?: number;
    signal?: AbortSignal;
}): Readonly<{
    begin(outside?: Set<any>): Promise<void>;
    vouchOf(bits: any): string;
    seal(names: any): Promise<void>;
}>;
