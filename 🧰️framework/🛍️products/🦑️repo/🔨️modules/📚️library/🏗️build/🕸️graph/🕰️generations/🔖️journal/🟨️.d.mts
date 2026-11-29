/** 📏️ The declared limits of the build journal. */
export const BUILD_JOURNAL_V1:Readonly<{directory:string;version:1;rowsPerLine:number;maximumOwners:number;rowsSuffix:string;brotliQuality:number}>;
/** 🧾️ The marker a finished step leaves. */
export interface BuildJournalStepV1{step:string;inputs:string;output:string}
/** 🗞️ One build journal on disk: the files of one key, its newest write and its bytes. */
export interface BuildJournalGroupV1{readonly key:string;readonly files:readonly string[];readonly newestMs:number;readonly bytes:number}
/** 🗞️ The files of a build journal. */
export const BUILD_JOURNAL_FILE_V1:RegExp;
/** 🧮️ Groups the listed files of the journal directory by build key. */
export function groupBuildJournalFilesV1(rows:readonly {name:string;modifiedMs:number;bytes?:number}[]):readonly BuildJournalGroupV1[];
/** 🧹️ The plan of one collection of dead build journals. */
export interface BuildJournalCollectionPlanV1{readonly dead:readonly BuildJournalGroupV1[];readonly kept:number;readonly usedBasisPoints:number|undefined;readonly pressed:boolean;readonly reason:"age"|"pressure"}
/** 🧹️ Picks the dead build journals, oldest first. */
export function planBuildJournalCollectionV1(input:{groups:readonly BuildJournalGroupV1[];nowMs:number;keepKey?:string;retainMilliseconds:number;pressureRetainMilliseconds:number;volume?:{totalBytes:number;freeBytes:number};highBasisPoints:number;lowBasisPoints:number}):BuildJournalCollectionPlanV1;
/** 🗑️ The typed result of one collection. */
export interface BuildJournalCollectionV1{readonly groups:number;readonly files:number;readonly bytes:number;readonly kept:number;readonly failed:number;readonly usedBasisPoints:number|undefined;readonly pressed:boolean;readonly reason:"age"|"pressure";readonly cancelled:boolean;readonly dryRun:boolean}
/** 🗑️ Removes the dead build journals of the store. */
export function collectBuildJournalsV1(input:{fs:any;root:string;now?:()=>number;keepKey?:string;pressureOnly?:boolean;dryRun?:boolean;signal?:AbortSignal;progress?:(row:{phase:"collect";done:number;total:number})=>unknown;retainMilliseconds?:number}):Promise<BuildJournalCollectionV1>;
/** 🔖️ The header of one build journal. */
export interface BuildJournalV1{version:1;key:string;state:"waves"|"sealed";parent:string|null;generation:number;repair?:{parent:string;receipt:string};identity:string;implementation:string;steps:readonly BuildJournalStepV1[];names?:readonly string[];done?:number;owners?:Readonly<Record<string,unknown>>;dropped?:readonly string[];returned?:readonly string[];derived?:readonly string[];rows?:readonly {file:string;sha256:string;bytes:number}[];manifest?:string;env?:{digest:string;parts?:unknown}}
/** 🔑️ The name of the journal of one build. */
export function buildJournalKeyV1(input:unknown):string;
/** 🔖️ Admits the header of one build journal. */
export function readBuildJournalV1(bytes:Uint8Array):BuildJournalV1;
/** 🧾️ Writes the rows of the owners of one wave. */
export function encodeJournalRowsV1(entries:readonly {name:string;mode:"u"|"a";rows:readonly unknown[]}[]):Buffer;
/** 🗜️ Packs the text of one rows file into its stored form. */
export function packJournalRowsV1(bytes:Uint8Array):Buffer;
/** 🗜️ Unpacks the stored form of one rows file. */
export function unpackJournalRowsV1(bytes:Uint8Array):Buffer;
/** 🧾️ Reads the rows of the owners of one wave back. */
export function decodeJournalRowsV1(bytes:Uint8Array):{name:string;mode:"u"|"a";rows:unknown[]}[];
/** 🔖️ The journal of the build that is under way, on the file port of the store. */
export function createBuildJournalV1(input:{fs:any;root:string;manifestPath:(digest:string)=>string;publish:(options:any)=>Promise<any>;settler:any;say?:(key:"resumed"|"resumedWaves"|"journalsCollected"|"journalsWouldCollect",fields:Readonly<Record<string,string|number>>)=>void;stepped?:(step:"storing"|"indexing"|"sealing")=>void|Promise<void>;now?:()=>number}):Readonly<{clear(key:string):Promise<void>;collect(input?:{claim?:unknown;keepKey?:string;pressureOnly?:boolean;dryRun?:boolean;signal?:AbortSignal;progress?:(row:{phase:"collect";done:number;total:number})=>unknown;retainMilliseconds?:number}):Promise<BuildJournalCollectionV1|undefined>;sealed(input:unknown):Promise<unknown>;wave(input:unknown):Promise<void>;resume(input:unknown):Promise<any>}>;
