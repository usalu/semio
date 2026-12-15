/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry: any): void;
/** 🧭️ Picks an indexed dependency source file through the original portable file map. */
export function buildTrackedSourceFile(context: any, projectName: any, preferred: any, basenameHint: any): any;
/** 📚️ Admits one packed semantic record directory only when every physical temporary and pack path fits. */
export function moduleSourceRecordCacheRootV1(workspaceRoot: any): string;
/** 🔍️ Parses one module through the canonical owned string interface and current project authority. */
export function importTargetsFromSource(text: any, file: any, workspaceRoot: any, projects: any, byPackage: any, locked: any): any[];
/** ⚡️ Reuses bounded source facts while resolving every full or incremental file against current authority, `context.edgeChunkOwners` owners at a time; the complete module facts are published only for `context.moduleGraphProjects` (every project when it is absent), so an owner that only gets its edges again costs no retained facts. */
export function collectImportEdges(workspaceRoot: any, projectFiles: any, projects: any, byPackage: any, locked: any, add: any, publication: any, scheduledFiles: any, context?: {}): Promise<void>;
/** 📇️ Publishes complete captured module facts after the original dependency phase. */
export function createMetadataImplementation(graph: any, _options: any, context: any): any;
/**
 * 🧭️ Selects changed module files from the original file map, or the complete owned file roster.
 * @param {{ fileMap?: { projectFileMap?: Record<string, { file: string, hash?: string }[]> }, filesToProcess?: { projectFileMap?: Record<string, { file: string, hash?: string }[]> } }} context
 */
export function projectFilesToProcess(context: {
    fileMap?: {
        projectFileMap?: Record<string, {
            file: string;
            hash?: string;
        }[]>;
    };
    filesToProcess?: {
        projectFileMap?: Record<string, {
            file: string;
            hash?: string;
        }[]>;
    };
}): Record<string, {
    file: string;
    hash?: string;
}[]>;
/** 🏭️ Validates complete authored producers independently of the selected executable projection. */
export function validateGeneratorOutputProducersV1(contracts: any, projects: any, workspaceRoot: any, selection: any, registry: any, context: any): Promise<void>;
/** 🕸️ Native manifests and package imports contribute edges without spawning a build or installer. */
export function createDependenciesImplementation(_options: any, context: any): Promise<any[]>;
/** 🌊️ The edges of an owner that only gets its edges again, one owner at a time and without reading a source: the module facts its published fragment holds are resolved against the owners, packages and lock of the current graph, its manifests are read as for every owner. Everything the owner consumed is in its own facts already (a changed source makes it stale and infers it again), so the answer equals the one the full edge discovery gives. Answers `edgesOf(name, node)`: the edges whose source is `name`, the lock dependencies of the package included. */
export function createStreamingEdgesImplementation(options: any, context: any): Promise<{
    edgesOf(name: any, node: any): any[];
}>;
/** 🏷️ Names this component as its roster entry does. */
export const component: "dependency-edges";
/** 📦️ How many owners the import edges of a graph are collected for at a time: the source facts of one slice are resolved into edges and dropped before the next slice is read, whatever the size of the workspace (the graph passes the chunk of the claim registry). */
export const EDGE_CHUNK_OWNERS: 128;
