import type { BuildGraphV1, BuildTargetV1, BuildProjectV1 } from "./🏗️build/🕸️graph/📋️model/🟦️.ts";
/** 🕸️ Actual JavaScript projection exports retain dynamic graph DATA as unknown. */
export function nxBuildDependencyImplementationV1():string;
export function nxBuildDependencyImplementationChangesV1():readonly string[];
export function nxBuildDependencyImplementationRevisionsV1():readonly Readonly<{path:string;sha256:string}>[];
export function nxBuildDependencyImplementationChangesFromV1(revisions:readonly Readonly<{path:string;sha256:string}>[]):readonly string[];
/** 🔒️ Whether the implementation sources are read through the captured reader of a sealed snapshot. */
export function nxBuildDependencySealedV1():boolean;
/** 🔄️ The revisions whose file changed on the live tree since they were read. */
export function nxBuildDependencyImplementationLiveChangesFromV1(revisions:readonly Readonly<{path:string;sha256:string}>[]):readonly Readonly<{path:string;sha256:string}>[];
export function nxBuildDependencyImplementationProbeV1(options?:{timeoutMilliseconds?:number;maximumBytes?:number}):Readonly<{identity:string;revisions:readonly Readonly<{path:string;sha256:string}>[]}>;
export function nxBuildEngineReferencesV1(source:string):readonly Readonly<{kind:"module"|"directory-url"|"file-url";specifier:string}>[];
export function nxBuildEngineSourceFileV1(owner:string,specifier:string):string;
export function nxBuildEngineWorkspacePackageFileV1(root:string,specifier:string):string|undefined;
export function nxBuildEngineClosureV1(policy?:import("./⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🟦️.ts").NxEnginePolicyV1):Readonly<{files:readonly string[];packages:readonly string[]}>;
export function nxBuildEngineClosureOfV1(input:{root:string;entries:readonly string[];policy?:import("./⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🟦️.ts").NxEnginePolicyV1;stamp?:(path:string)=>unknown;memoDirectory?:string}):Readonly<{files:readonly string[];packages:readonly string[]}>;
export function nxBuildEngineFilesDigestV1(root:string,files:readonly string[],identity?:readonly string[]):string;
export function nxBuildEngineDigestV1(family?:"generic"|"native"):string;
export function nxBuildEngineInputsV1(family?:"generic"|"native"):readonly unknown[];
export function nxOutputsCacheableV1(outputs:readonly unknown[]):boolean;
export function projectBuildTargetForNxV1(target:BuildTargetV1,name?:string):NxProjectedTargetV1;
export function liftNxNamedInputReferencesV1<T extends Record<string,{namedInputs?:Record<string,unknown[]>;targets?:Record<string,{inputs?:unknown[]}>}>>(projects:T):T;
export function shareNxProjectInputsV1<T extends Record<string,{namedInputs:Record<string,unknown[]>}>>(projects:T):T;
export function projectBuildGraphForNxV1(graph:BuildGraphV1):NxProjectedGraphV1;
export function projectBuildDependenciesForNxV1(graph:BuildGraphV1,context:NxDependencyContextV1):BuildGraphV1["dependencies"];
export function createDependencies(options:unknown,context:unknown):Promise<BuildGraphV1["dependencies"]>;
export function projectBuildDependencyAuthorityV1(workspaceRoot:string,graph:BuildGraphV1,digest:string,owners:readonly(readonly[string,string])[],identity:string):string;
export function dependencyResolutionAuthority(workspaceRoot:string,projects:unknown):Promise<string>;
declare const plugin:Readonly<{name:string;createNodesV2:readonly[string,(files:readonly string[],options:unknown,context:{workspaceRoot:string})=>Promise<readonly(readonly[string,NxProjectedGraphV1])[]>]}>;
export default plugin;

/** 🔌️ Owns the private backend DATA projection without exporting task-runner package types. */
export interface NxProjectedTargetV1{executor:string;inputs?:unknown[];outputs?:string[];dependsOn?:BuildTargetV1["dependsOn"];cache?:boolean;continuous?:boolean;options?:Record<string,unknown>;configurations?:Record<string,Record<string,unknown>>;[key:string]:unknown}
export interface NxProjectedProjectV1{name:string;root:string;targets:Record<string,NxProjectedTargetV1>;namedInputs:Record<string,unknown[]>;[key:string]:unknown}
export interface NxProjectedGraphV1{projects:Record<string,NxProjectedProjectV1>;externalNodes:Record<string,unknown>}
export interface NxDependencyContextV1{workspaceRoot:string;projects:Record<string,BuildProjectV1>;externalNodes?:Record<string,unknown>;fileMap?:{projectFileMap:Record<string,readonly{file:string}[]>;nonProjectFiles:readonly{file:string}[]}}

/** 🔌️ Names both executor families' external package roots before graph selection. */
export function nxBuildEngineExternalInputsV1():readonly string[];
