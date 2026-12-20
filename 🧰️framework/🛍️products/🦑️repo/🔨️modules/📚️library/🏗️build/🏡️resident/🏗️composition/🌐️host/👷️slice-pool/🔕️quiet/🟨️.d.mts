export type ImplementationQuietPolicyV1={readonly milliseconds:number;readonly maximumMilliseconds:number;readonly totalMaximumMilliseconds?:number;readonly floorMilliseconds?:number};
export function quietBudgetV1(policy:ImplementationQuietPolicyV1,spentMilliseconds:number):ImplementationQuietPolicyV1;
export type ImplementationQuietVerdictV1=Readonly<{quiet:boolean;quietForMilliseconds:number;newestPath?:string}>;
export function implementationDriftPathsV1(cause:unknown):string[];
export function implementationStampsV1(paths:Iterable<string>,stat?:(path:string)=>{ctimeMs:number}):Map<string,number|undefined>;
export function implementationQuietV1(input:{stamps:Iterable<readonly [string,number|undefined]>;nowMs:number;quietMilliseconds:number}):ImplementationQuietVerdictV1;
export function implementationPathShownV1(root:unknown,path:string|undefined):string;
export function awaitImplementationQuietV1(input:{paths:Iterable<string>;policy:ImplementationQuietPolicyV1;heartbeatMilliseconds:number;signal?:AbortSignal;announce?:(verdict:ImplementationQuietVerdictV1,waitedMilliseconds:number)=>void;stamps?:(paths:Iterable<string>)=>Map<string,number|undefined>;now?:()=>number}):Promise<number>;
/** 🧩️ An import that a restart cause names as not there yet. */
export type MissingImportV1=Readonly<{specifier:string;importer:string;target:string}>;
/** 🧩️ The import a worker's restart cause says is not there; nothing for any other cause. */
export function missingImportOfV1(cause:unknown):MissingImportV1|undefined;
/** 🧩️ The module the loader of the runtime says is not there (`Cannot find module '<specifier>' from '<importer>'`, a relative or absolute specifier and an absolute importer); nothing for any other cause. */
export function missingModuleOfV1(cause:unknown):MissingImportV1|undefined;
export type LiveMissingModuleV1=Readonly<{specifier:string;importer?:never;target:string;root:string;parent:string}>;
export function liveMissingModuleOfV1(cause:unknown,root:unknown,frozen?:string):LiveMissingModuleV1|undefined;
/** 🪞️ The same missing import below another root: every path below `from` moved to the same place below `to`; nothing when neither path is below `from`. */
export function missingUnderV1(missing:MissingImportV1,from:string,to:string):MissingImportV1|undefined;
/** 🛬️ Whether a file the missing import names exists now. */
export function missingImportLandedV1(missing:MissingImportV1|LiveMissingModuleV1,stat?:(path:string)=>{isFile():boolean}):boolean;
/** 🕰️ The last change of the importer and of the directory the missing file lands in. */
export function missingImportStampsV1(missing:MissingImportV1|LiveMissingModuleV1,stat?:(path:string)=>{ctimeMs:number}):Map<string,number|undefined>;
/** ⏳️ Waits for a missing import to land, settle or run out of budget. */
export function awaitMissingImportV1(input:{missing:MissingImportV1|LiveMissingModuleV1;policy:Pick<ImplementationQuietPolicyV1,"milliseconds"|"maximumMilliseconds">;heartbeatMilliseconds:number;signal?:AbortSignal;announce?:(quietForMilliseconds:number,waitedMilliseconds:number)=>void;stat?:(path:string)=>{ctimeMs:number;isFile():boolean};now?:()=>number}):Promise<Readonly<{outcome:"landed"|"gone"|"settled"|"exhausted"|"aborted"|"unavailable";waited:number;quietFor?:number}>>;
/** 🖋️ Who last changed a file and when, as far as this machine knows. */
export function lastChangeOfV1(path:string,ports?:{stat?:(path:string)=>{ctimeMs:number};git?:(path:string)=>string}):Readonly<{at?:string;author?:string}>;
/** 🤐️ Whether a worker has reported nothing for the whole silence bound (finite, positive). */
export function sliceSilentV1(input:{observedMs:number;nowMs:number;limitMilliseconds:number}):boolean;
