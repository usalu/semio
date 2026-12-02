import type {EdgeReadsV1} from "../🧵️edge-reads/🟨️.mjs";
import type {EnvironmentIndexV1} from "../🧩️environment-components/🟨️.mjs";
import type {GenerationFilePortV1} from "../🟨️.mjs";
/** 📼️ The declared limits of owner records. */
export const OWNER_RECORD_POLICY_V1:Readonly<{version:1;headRecords:number;retain:number;minimumAgeMilliseconds:number;maximumKeys:number;maximumRecordBytes:number;stampDigits:number;idDigits:number;seqDigits:number;maximumSeq:number;readParallel:number}>;
/** 🗣️ The bilingual texts of owner publication. */
export const OWNER_RECORD_MESSAGES_V1:Readonly<Record<"en"|"de",Readonly<Record<OwnerRecordMessageKeyV1,string>>>>;
export type OwnerRecordMessageKeyV1="verified"|"usable"|"stale"|"failed"|"cancelled";
/** 💬️ Renders one message in the given language. */
export declare function renderOwnerRecordMessageV1(key:OwnerRecordMessageKeyV1,fields:Readonly<Record<string,string|number>>,language:"en"|"de"):string;
/** 🧾️ One published owner record. */
export interface OwnerRecordV1{readonly version:1;readonly kind:"edges";readonly name:string;readonly id:string;readonly inference:string;readonly inputs:string|null;readonly fragment:string;readonly implementation:string;readonly keys:readonly string[];readonly stamps:readonly string[];readonly readsDigest:string;readonly seq:number;readonly at:number;readonly by:string}
/** 🧾️ Makes the record of one owner under a pinned environment. */
export declare function makeOwnerRecordV1(input:{readonly row:{readonly name:string;readonly root:string;readonly nativeRoot?:string|null};readonly reads:EdgeReadsV1|undefined;readonly inference:string;readonly inputs?:string|null;readonly fragment:string;readonly implementation:string;readonly seq:number;readonly at:number;readonly by:string},index:EnvironmentIndexV1):OwnerRecordV1;
/** 🔀️ The record naming another fragment document with another counter, its id made again. */
export declare function retargetOwnerRecordV1(record:OwnerRecordV1,target:{readonly fragment:string;readonly seq?:number}):OwnerRecordV1;
/** 🔍️ Admits one stored record. */
export declare function readOwnerRecordV1(bytes:Uint8Array):OwnerRecordV1;
/** 🧷️ The digest of the observation rows of an owner under a pin: undefined for an owner the pin did not observe. */
export type OwnerFactsV1=(name:string)=>string|undefined;
/** 🧷️ Whether the facts of a record hold under the facts of a pin (always without facts). */
export declare function ownerFactsHoldV1(record:OwnerRecordV1,facts:OwnerFactsV1|undefined):boolean;
/** ✅️ Whether a record holds under the pinned environment, implementation and facts. */
export declare function ownerRecordHoldsV1(record:OwnerRecordV1,index:EnvironmentIndexV1,implementation:string,facts?:OwnerFactsV1):boolean;
/** 🔬️ The first component that moved, or undefined. */
export declare function movedComponentV1(record:OwnerRecordV1,index:EnvironmentIndexV1,implementation:string,facts?:OwnerFactsV1):string|undefined;
/** 🌳️ The consistent view of a pinned environment. */
export interface OwnerViewV1{readonly environment:string;readonly implementation:string;readonly chosen:readonly OwnerRecordV1[];readonly stale:readonly {readonly name:string;readonly component:string|undefined}[];readonly missing:readonly string[];readonly generation:string;readonly usable:number;readonly total:number}
export declare function assembleOwnerViewV1(input:{readonly heads:ReadonlyMap<string,readonly OwnerRecordV1[]>;readonly index:EnvironmentIndexV1;readonly implementation:string;readonly names:Iterable<string>;readonly facts?:OwnerFactsV1}):OwnerViewV1;
/** 🚦️ The order a verifier works in. */
export declare function verifierQueueV1(view:OwnerViewV1,wanted?:readonly string[]):string[];
/** 🎲️ The owners an audit re-derives. */
export declare function auditSampleV1(view:OwnerViewV1,count:number):string[];
/** 🎯️ Whether a closure of owners can be answered. */
export declare function closureReadyV1(view:OwnerViewV1,names:Iterable<string>):Readonly<{ready:boolean;blockers:string[]}>;
/** 🗄️ The immutable owner record store. */
export interface OwnerRecordStoreV1{put(record:OwnerRecordV1):Promise<boolean>;nextSeq(name:string):Promise<number>;heads(names:Iterable<string>,options?:{signal?:AbortSignal}):Promise<{heads:Map<string,OwnerRecordV1[]>;corrupt:number}>;fragments(options?:{signal?:AbortSignal}):Promise<Set<string>>;sweep(input:{names:Iterable<string>;pinned?:ReadonlySet<string>;signal?:AbortSignal}):Promise<{removed:number;kept:number}>}
export declare function createOwnerRecordStoreV1(input:{fs:GenerationFilePortV1;root:string;now?:()=>number}):OwnerRecordStoreV1;
/** ✔️ The verifier of owners. */
export interface OwnerVerificationV1{readonly published:number;readonly failed:readonly {name:string;reason:string}[];readonly cancelled:boolean;readonly done:number;readonly total:number}
export declare function verifyOwnersV1(input:{queue:readonly string[];derive:(name:string,signal?:AbortSignal)=>Promise<{row:{name:string;root:string;nativeRoot?:string|null};reads:EdgeReadsV1|undefined;inference:string;inputs?:string|null;fragment:string}|undefined>;store:OwnerRecordStoreV1;index:EnvironmentIndexV1;implementation:string;by:string;now?:()=>number;signal?:AbortSignal;progress?:(row:{phase:"owners";done:number;total:number})=>unknown;say?:(key:OwnerRecordMessageKeyV1,fields:Readonly<Record<string,string|number>>)=>void}):Promise<OwnerVerificationV1>;
/** 📤️ Publishes the records of owner rows; returns how many were written. */
export declare function publishOwnerRowsV1(input:{owners:Readonly<Record<string,{readonly root:string;readonly kind:string;readonly fragment?:string;readonly nativeRoot?:string;readonly tag?:string;readonly reads?:EdgeReadsV1}>>;index:EnvironmentIndexV1;implementation:string;store:OwnerRecordStoreV1;facts?:OwnerFactsV1;at:number;by:string;signal?:AbortSignal;progress?:(row:{phase:"owners";done:number;total:number})=>unknown}):Promise<{published:number;skipped:number;total:number}>;
