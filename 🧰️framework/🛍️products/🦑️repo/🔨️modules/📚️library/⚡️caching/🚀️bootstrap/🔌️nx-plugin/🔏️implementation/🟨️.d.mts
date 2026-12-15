/** 🧬️ Pins the engine named input to the exact schema bytes this implementation evaluated. */
export const nxEngineNamedInputV1: string;
export const nxEngineNativeNamedInputV1: string;
/** 🔏️ Refuses the plugin root, its private leaves, schemas or contract owners changed after actual module evaluation. */
export function nxBuildDependencySourceIdentityV1(): string;
/** 🧾️ The revisions of the sources this implementation evaluated. */
export function nxBuildDependencySourceRevisionsV1(): readonly Readonly<{path:string;sha256:string}>[];
/** 👁️ Which of the given revisions no longer equal the physical Source DATA. */
export function nxBuildDependencySourceChangesFromV1(revisions: readonly Readonly<{path:string;sha256:string}>[]): readonly string[];
/** 🔒️ Whether the sources are read through the captured reader of a sealed snapshot. */
export function nxBuildDependencySourcesSealedV1(): boolean;
/** 🔄️ The revisions whose file changed on the live tree since they were read (the lane-bound path when there is one). */
export function nxBuildDependencySourceLiveChangesFromV1(revisions: readonly Readonly<{path:string;sha256:string}>[]): readonly Readonly<{path:string;sha256:string}>[];
/** 🌱️ A fresh process evaluates the current projection sources and reports identity and revisions. */
export function nxBuildDependencySourceProbeV1(options?: {execPath?:string;timeoutMilliseconds?:number;maximumBytes?:number;run?:(...args:any[])=>any;root?:string}): Readonly<{identity:string;revisions:readonly Readonly<{path:string;sha256:string}>[]}>;

/** 👁️ Observes current physical dependency Source DATA before delegating to a child that loads mutable workspace modules. */
export function nxBuildDependencySourceChangesV1(): readonly string[];
