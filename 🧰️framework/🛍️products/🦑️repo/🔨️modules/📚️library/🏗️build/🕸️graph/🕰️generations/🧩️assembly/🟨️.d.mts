type Edge=Readonly<{source:string;target:string}>;
type Fragment=Readonly<{name:string;root:string;kind:"project"|"unavailable";node:unknown;edges:readonly Edge[]}>;
export type GenerationAssemblyGlobalV1=Readonly<{edges?:readonly Edge[];externalNodes?:Readonly<Record<string,unknown>>;unavailable?:readonly {root:string}[]}>;
/** 🔎️ Admits the bounded external input references of a generation: an array of non-empty names within the schema limits, else a typed refusal. */
export function readGenerationExternalInputsV1(value:unknown):readonly string[];
/** 🔎️ The node a named external input stands for: the name itself, or its `npm:` form, else nothing. */
export function resolveGenerationExternalInputV1(nodes:Readonly<Record<string,unknown>>|undefined,name:string):string|undefined;
/** 🧺️ Walks scoped dependencies over the caller's held fragments. */
export function walkGenerationClosureV1(roots:readonly string[],port:Readonly<{
 has(name:string):boolean;ownerNames():readonly string[];read(names:readonly string[]):Promise<readonly Fragment[]>;
}>,neighbors?:(fragment:Fragment)=>readonly string[]):Promise<Set<string>>;
/** 🌊️ Assembles scoped projects and their exact graph metadata from held fragments. */
export function assembleGenerationStreamV1(manifest:Readonly<{owners:Readonly<Record<string,unknown>>;generation:number;membership:string}>,
 options:Readonly<{names?:readonly string[];externalInputs?:readonly string[];compare?:(a:string,b:string)=>number;signal?:AbortSignal}>,
 port:Readonly<{readGlobal():Promise<GenerationAssemblyGlobalV1>;readFragment(name:string):Promise<Fragment|undefined>}>):Readonly<{
 nodes():AsyncIterable<[string,unknown]>;finish():Promise<{dependencies:Edge[];externalNodes:Record<string,unknown>;unavailable:unknown[];generation:number;membership:string}>;
}>;
