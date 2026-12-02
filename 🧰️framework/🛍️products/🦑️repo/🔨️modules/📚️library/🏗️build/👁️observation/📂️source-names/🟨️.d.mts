/** 🧹️ The entries that are source: noise, generated output, machine-local and hollow directories are dropped. */
export function sourceTreeFilterV1<T>(entries: readonly T[], nameOf: (entry: T) => string, isDirectory: (entry: T) => boolean, isHollow?: (entry: T) => boolean): T[];
/** 🕳️ Whether a directory holds no source file anywhere below it; `entriesOf` lists a directory, `depth` bounds the walk. */
export function hollowDirectoryV1(path: string, entriesOf: (path: string) => readonly Readonly<{ name: unknown; isDirectory(): boolean; isSymbolicLink(): boolean }>[], join: (directory: string, name: string) => string, depth?: number): boolean;
/** 🤖️ Whether a path lies below a machine-local directory, in either spelling of the separator. */
export function isMachineLocalPathV1(path: unknown, directory?: boolean): boolean;
/** 🤖️ Whether an observation row (its kind and its path) is a fact about a machine-local path. */
export function machineLocalRowV1(kind: string, path: unknown): boolean;
