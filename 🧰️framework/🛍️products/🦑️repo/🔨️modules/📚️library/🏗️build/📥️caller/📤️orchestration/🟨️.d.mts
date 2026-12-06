import type { NativeBuildCallerCapabilitiesV1,ParentBuildGraphIdentityV1 } from "../📋️contract/🟦️.ts";

/** 🎯️ Names one declared neutral build task and its explicit mode. */
export interface BuildOrchestrationTaskV1 {readonly project:string;readonly target:string;readonly configuration?:"prototype"|"release"}
/** 🧰️ Selects the declared child task and its execution options. */
export interface BuildOrchestrationChildV1 {readonly project:string;readonly target:string;readonly configuration?:"prototype"|"release"|"build-mode";readonly skipCache?:true;readonly outputStyle?:"static"|"stream"|"stream-without-prefixes"}
/** 🧭️ Declares the bounded children of an orchestration target, or the one Repo operation it is the Original of. */
export type BuildOrchestrationDeclarationV1 = {readonly version:1;readonly kind:"orchestration";readonly children:readonly BuildOrchestrationChildV1[]}|{readonly version:1;readonly kind:"orchestration";readonly operation:readonly string[]}
/** 📋️ Carries the exact admitted task closure without issuing process authority. */
export interface BuildOrchestrationContextV1 {readonly version:1;readonly task:BuildOrchestrationTaskV1;readonly targets:readonly {readonly project:string;readonly target:string;readonly delegation:BuildOrchestrationDeclarationV1|null}[]}
/** 🗺️ Provides only the graph fields consumed by orchestration projection. */
export interface BuildOrchestrationProjectV1 {readonly targets?:Readonly<Record<string,{readonly execution?:unknown;readonly metadata?:unknown;readonly configurations?:Readonly<Record<string,unknown>>}>>}
/** 🪆️ Tells whether an execution declaration is an orchestration that delegates to children or to one declared Repo operation. */
export function buildOrchestrationDelegatesV1(execution:unknown):boolean;
/** 🧭️ Captures and validates the declared bounded task closure from an admitted graph. */
export function buildOrchestrationContextV1(projects:Readonly<Record<string,BuildOrchestrationProjectV1>>,selection:Readonly<{project:string;target:string;configuration?:string}>):BuildOrchestrationContextV1|undefined;
/** 🧬️ Binds the descriptor identity of a held orchestration graph. */
export function buildOrchestrationGraphIdentityV1(graph:Readonly<{admission?:Readonly<{selection:unknown}>}>,path:string|undefined,digest:string|undefined):ParentBuildGraphIdentityV1;

/** 📤️ Validates carried data and projects child capabilities without issuing an Original. */
export function projectBuildOrchestrationCapabilitiesV1(envelope:unknown,workspaceRoot:string,tool:string,value:unknown,now:number,parentGraph?:ParentBuildGraphIdentityV1):NativeBuildCallerCapabilitiesV1;

/** 🔏️ Requires the complete carried closure to match its immutable admitted graph. */
export function requireBuildOrchestrationContextV1(projects:Readonly<Record<string,BuildOrchestrationProjectV1>>,value:unknown):BuildOrchestrationContextV1;

/** 🔏️ Binds projected authority to the actual evaluated helper and closed contracts. */
export function buildOrchestrationSourceIdentityV1(): string;
