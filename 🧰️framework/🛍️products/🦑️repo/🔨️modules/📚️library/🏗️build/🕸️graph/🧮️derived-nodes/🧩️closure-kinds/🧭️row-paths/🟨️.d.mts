/** 🧭️ Everything that can change what one observed row says, as workspace-relative names, so a dirty set that names none of them leaves the row alone: the files it read or probed (`paths`, a probe of an absent name included), the directories whose entries a relative resolution probed (`dirs`), the registry file an owner row was read from, and `outside` for a row the journal cannot vouch for and that is therefore checked by asking it again (a bare module resolution, which depends on install trees, manifests and compiler configuration that no path list can bound soundly, and every row about a path above the checkout); `volatile` only for a row nothing is known about.
 * @param {{kind:string;path:string;fact?:unknown}} row
 * @param {(path:string)=>string} relative maps an absolute path to the workspace-relative name (a name outside the workspace is the volatile marker)
 * @param {string} volatileMarker */
export function rowPathsV1(row: {
    kind: string;
    path: string;
    fact?: unknown;
}, relative: (path: string) => string, volatileMarker: string): {
    paths: string[];
    dirs: string[];
    outside: boolean;
    volatile: boolean;
};
/** 🌳️ Whether a name lies below one of the roots (directories that were added, removed or renamed, so everything that was or is below them moved). */
export function belowRootsV1(name: any, roots: any): boolean;
/** 🧪️ Whether a dirty set can move a row whose reach is `meta`: the row is touched when the set names a file it read or probed, an entry of a directory it probed, anything below a changed directory subtree, or anything in a region the journal does not watch.
 * @param {{paths:readonly string[];dirs:readonly string[];volatile:boolean}} meta
 * @param {{paths:ReadonlySet<string>;directories:ReadonlySet<string>;subtrees?:ReadonlySet<string>;excluded?:(path:string)=>boolean}} dirty */
export function rowTouchedV1(meta: {
    paths: readonly string[];
    dirs: readonly string[];
    volatile: boolean;
}, dirty: {
    paths: ReadonlySet<string>;
    directories: ReadonlySet<string>;
    subtrees?: ReadonlySet<string>;
    excluded?: (path: string) => boolean;
}): boolean;
/** 🗂️ The summary of a dirty set the row test needs: its paths, every directory it names or lies in, and the roots of the subtrees that were added, removed or renamed.
 * @param {{paths:readonly string[];directories?:readonly string[];excluded?:(path:string)=>boolean}} dirty */
export function dirtySummaryV1(dirty: {
    paths: readonly string[];
    directories?: readonly string[];
    excluded?: (path: string) => boolean;
}): {
    excluded?: (path: string) => boolean;
    paths: Set<string>;
    directories: Set<string>;
    subtrees: Set<string>;
};
/** 🧮️ The dirty summary of a read that has no change journal: the fact rows that were just verified against the disk and no longer hold are exactly what moved since the generation, so their reach (files and probed directories) is the set the closure parts are tested against; a row about a path above the checkout is checked once per pass by the settler itself, a row nothing is known about marks its parts volatile, which are always asked again. A part that holds no stale row can reach none of them, so it is never skipped wrongly.
 * @param {Iterable<{kind:string;path:string;fact?:unknown}>} rows @param {(path:string)=>string} relative @param {string} volatileMarker */
export function staleSummaryV1(rows: Iterable<{
    kind: string;
    path: string;
    fact?: unknown;
}>, relative: (path: string) => string, volatileMarker: string): {
    excluded?: (path: string) => boolean;
    paths: Set<string>;
    directories: Set<string>;
    subtrees: Set<string>;
};
/** 🧾️ The stamp of one path as it is on the disk now: the sha256 of the bytes of a file (remembered by its size, times and inode, so an untouched file is read once per process), the sorted names and kinds of a directory, the target of a link, `-` for an absent path; undefined when the path cannot be read, which no vouch may rest on. With `cheap` a file is stamped by its size, both times and inode alone (never read), and a file written within the last two seconds has none: for the install trees and build outputs below the paths the journal does not watch, which are far too many and too large to hash at every start.
 * @param {string} absolute @param {number} [memoEntries] @param {boolean} [cheap] */
export function stampOfV1(absolute: string, memoEntries?: number, cheap?: boolean): Promise<any>;
