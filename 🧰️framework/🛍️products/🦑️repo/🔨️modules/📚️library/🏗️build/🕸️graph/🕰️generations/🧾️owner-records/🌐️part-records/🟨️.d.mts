import type {GenerationFilePortV1} from "../../🟨️.mjs";
/** 📼️ The declared limits of part records. */
export const PART_RECORD_POLICY_V1:Readonly<{version:1;parts:readonly ("frontier"|"facts"|"global")[];maximumRecordBytes:number;maximumSliceBytes:number;candidates:number;seqDigits:number;idDigits:number}>;
/** 🗣️ The bilingual texts of part publication. */
export const PART_RECORD_MESSAGES_V1:Readonly<Record<"en"|"de",Readonly<Record<string,string>>>>;
export type PartV1="frontier"|"facts"|"global";
/** 💬️ Renders one message in the given language. */
export declare function renderPartRecordMessageV1(key:string,fields:Readonly<Record<string,unknown>>,language:"en"|"de"):string;
/** 🪪️ The digest of one slice. */
export declare function sliceDigestV1(slice:unknown):string;
/** 🧮️ The plain merge of the slices of one part. */
export declare function mergePartV1(part:PartV1,slices:ReadonlyMap<string,any>|Readonly<Record<string,any>>):any;
/** 🗺️ What a part needs against the record before it. */
export declare function planPartV1(input:{previous?:{readonly inputs:Readonly<Record<string,string>>};contributions:ReadonlyMap<string,string>|Readonly<Record<string,string>>}):Readonly<{derive:string[];keep:string[];drop:string[]}>;
/** 📦️ One stored part record. */
export interface PartRecordV1{readonly version:1;readonly kind:"part";readonly part:PartV1;readonly env:string;readonly inputs:Readonly<Record<string,string>>;readonly value:string;readonly membership:string|null;readonly id:string;readonly seq:number;readonly at:number;readonly by:string}
/** 🧾️ Makes the record of one part under one environment. */
export declare function makePartRecordV1(input:{part:PartV1;env:string;inputs:Readonly<Record<string,string>>;value:string;membership?:string|null;seq:number;at:number;by:string}):Readonly<PartRecordV1>;
/** 🔍️ Admits one stored record. */
export declare function readPartRecordV1(bytes:Uint8Array):Readonly<PartRecordV1>;
/** 🗄️ The immutable store of part records and slices. */
export interface PartRecordStoreV1{put(record:PartRecordV1):Promise<boolean>;newest(part:PartV1,env:string,options?:{signal?:AbortSignal}):Promise<PartRecordV1|undefined>;latest(part:PartV1,options?:{signal?:AbortSignal}):Promise<PartRecordV1|undefined>;nextSeq(part:PartV1):Promise<number>;putSlice(slice:unknown):Promise<string>;slice(digest:string):Promise<any|undefined>;sweepSlices(input:{keep:ReadonlySet<string>;signal?:AbortSignal}):Promise<{removed:number}>}
export declare function createPartRecordStoreV1(input:{fs:GenerationFilePortV1;root:string;now?:()=>number}):PartRecordStoreV1;
/** 🧱️ Assembles one part under one environment, deriving only the contributors that moved. */
export declare function assemblePartV1(input:{part:PartV1;env:string;store:PartRecordStoreV1;contributions:ReadonlyMap<string,string>|Readonly<Record<string,string>>;derive:(names:string[],signal?:AbortSignal)=>Promise<ReadonlyMap<string,any>>|ReadonlyMap<string,any>;persist:(value:any,slices:ReadonlyMap<string,any>)=>Promise<string>|string;membership?:string|null;by:string;now?:()=>number;signal?:AbortSignal;say?:(key:string,fields:Record<string,unknown>)=>void}):Promise<Readonly<{record:PartRecordV1;derived:string[];kept:number;dropped:string[];total:number}>>;
/** 📦️ The digests of the three global parts of a sealed manifest. */
export declare function partsOfManifestV1(manifest:any):Readonly<{global:string;facts:string;frontier:string|null;membership:string|null}>;
/** 🎯️ The parts an answer under an environment stands on. */
export declare function partsOfEnvironmentV1(input:{store:PartRecordStoreV1;env:string;manifest?:any;signal?:AbortSignal}):Promise<Readonly<{complete:boolean;sealed:boolean;missing:string[];global?:string;facts?:string;frontier:string|null;membership:string|null}>>;
/** 📤️ Publishes the three global parts of a manifest as part records of its environment. */
export declare function publishPartsOfManifestV1(input:{store:PartRecordStoreV1;manifest:any;facts?:Readonly<Record<string,string>>;by:string;now?:()=>number;signal?:AbortSignal}):Promise<PartV1[]>;
/** 🛡️ The stored documents the newest part records name. */
export declare function retainedPartsV1(store:PartRecordStoreV1):Promise<{fragments:string[];indexes:string[];frontiers:string[]}>;
