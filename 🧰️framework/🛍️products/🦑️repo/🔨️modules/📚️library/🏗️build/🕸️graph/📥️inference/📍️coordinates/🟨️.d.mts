/** 📍️ File coordinates shared by inference and captured implementation observations. */
export {TARGET_EXECUTION_SCHEMA,TARGET_CACHE_SCHEMA,TARGET_WORK_SCHEMA,LIBRARY_ROOT,LIBRARY_URL,RUNTIME_COMPONENT_MODULE,NATIVE_HOST_MODULE,COMPONENT_DEPLOYMENT_MODULE,INSTALLATION_IDENTITY_MODULE,INSTALLATION_IDENTITY_SCHEMA,BROWSER_SESSION_MODULE,PLAYGROUND_COMPOSITION_MODULE,SOURCE_INPUT_MODULE,COMMAND_INPUT_MODULE,OWNER_ARGUMENTS_MODULE,PROJECT_INPUT_MODULE,BUILD_MODE_MODULE,BUILD_MODE_API,OBSERVATION_MODULE,CARGO_EXECUTION_MODULE,CARGO_EXECUTION_SCHEMA,SCRIPT_PROVIDER_DESIGNATION,SCRIPT_PROVIDER_DESIGNATION_SCHEMA} from "./📋️paths/🟨️.mjs";
export {requirePhysicalSourceV1,readPhysicalSource,readBuildOwnerRegistrySourceV1} from "./📖️physical/🟨️.mjs";
/** 🏷️ Names this component as its roster entry does. */
export const component:"coordinates";
/** 🔌️ Declares that this component needs no sibling. */
export function wire():void;
export const PROJECT_BASENAME:string;
export const SCRIPT_BASENAME:string;
export const DEFAULT_EXECUTOR:string;
/** 🧾️ A policy document read from the physical Source: authored data, closed by its schema. */
export type PolicyDocumentV1=Readonly<Record<string,unknown>>;
export const targetExecutionSchema:PolicyDocumentV1;
export const targetWorkSchema:PolicyDocumentV1;
export const targetCacheSchema:PolicyDocumentV1;
export const POLICY:PolicyDocumentV1;
/** 🗺️ Owns the workspace named inputs independently of cache and toolchain policy. */
export const WORKSPACE_POLICY:PolicyDocumentV1;
/** 🗂️ The plugin's model directory: its atomically swapped head and every immutable generation. */
export function componentModelOutputV1(cratePath:string,mode?:string):string;
export const PLUGIN_MODULES_ROOT:string;
export const WORKSPACE_OWNERSHIP:Readonly<{collections:Readonly<{names:readonly string[];moduleMember:string}>}&Record<string,unknown>>;
export const EXAMPLE_COLLECTIONS:readonly string[];
export function buildPath(path:string):string;
export function owned(path:string,root:string):boolean;
/** 🧫️ Exact example ancestry preserves a genuine module name and refuses nested collections. */
export function exampleCollectionPath(path:string):boolean;
/** 🧮️ Nx minimatch exclusions carry the same exact collection and module ancestry. */
export function exampleCollectionInputs(root:string):readonly string[];
/** 🤝️ Locates the records of the owners, shared by every selection. */
export function ownerRecordDirectory(workspaceRoot:string):string;
/** 🗂️ Locates immutable build inference source facts. */
export function workspaceDataDirectory(workspaceRoot:string):string;
