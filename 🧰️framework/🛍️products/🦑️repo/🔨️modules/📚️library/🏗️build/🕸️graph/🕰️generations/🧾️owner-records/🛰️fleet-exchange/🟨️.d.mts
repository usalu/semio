import type {EnvironmentIndexV1} from "../../🧩️environment-components/🟨️.mjs";
import type {OwnerRecordStoreV1,OwnerRecordV1} from "../🟨️.mjs";
import type {PartRecordStoreV1,PartV1} from "../🌐️part-records/🟨️.mjs";
/** 📼️ The declared limits of the fleet exchange of owner records. */
export const FLEET_POLICY_V1:Readonly<{version:1;domain:string;headRecords:number;maximumNoteBytes:number;maximumRecordBytes:number;maximumPartRecordBytes:number;maximumDocumentBytes:number;maximumSliceBytes:number;concurrency:number;batch:number;retryMilliseconds:number;ownerDirectory:string;ownerExtension:string;parts:Readonly<Record<PartV1,Readonly<{directory:string;extension:string}>>>}>;
/** 🗣️ The bilingual texts of the fleet exchange. */
export const FLEET_MESSAGES_V1:Readonly<Record<"en"|"de",Readonly<Record<FleetMessageKeyV1,string>>>>;
export type FleetMessageKeyV1="published"|"fetched"|"partsFetched"|"partsPublished"|"sliceFetched"|"slicePublished"|"failed";
/** 💬️ Renders one message in the given language. */
export declare function renderFleetMessageV1(key:FleetMessageKeyV1,fields:Readonly<Record<string,string|number>>,language:"en"|"de"):string;
/** 🔑️ The key of one head in the fleet store. */
export declare function fleetKeyV1(kind:"owner"|"part",fields:readonly string[]):string;
/** 🌳️ The fingerprint of an observed tree. */
export declare function treeFingerprintV1(input:{readonly identity:string;readonly platform:string;readonly code:string;readonly index:EnvironmentIndexV1;readonly facts?:(name:string)=>string|undefined}):string;
/** 📦️ One blob of the fleet store: its SHA-256 and size. */
export interface FleetBlobV1{readonly hash:string;readonly size:number}
/** 🧾️ One entry of the head of an owner. */
export interface FleetHeadEntryV1{readonly id:string;readonly at:number;readonly record:FleetBlobV1;readonly fragment:FleetBlobV1}
/** 🔍️ Admits the head note of one owner. */
export declare function readOwnerNoteV1(bytes:Uint8Array,name:string):Readonly<{version:1;kind:"owner";name:string;entries:readonly FleetHeadEntryV1[]}>;
/** 🔎️ Admits the head note of one part of a tree. */
export declare function readPartNoteV1(bytes:Uint8Array,expected:{part:PartV1;env:string;tree:string}):Readonly<{version:1;kind:"part";part:PartV1;env:string;tree:string;record:FleetBlobV1;document:FleetBlobV1}>;
/** 🪪️ The digest of what a plan graph was asked for. */
export declare function sliceRequestDigestV1(request:{readonly arguments?:readonly string[];readonly tool?:string;readonly graphPolicy?:string}):string;
/** 🔬️ Admits the head note of one plan graph of a tree. */
export declare function readSliceNoteV1(bytes:Uint8Array,expected:{tree:string;request:string}):Readonly<{version:1;kind:"slice";tree:string;request:string;document:FleetBlobV1}>;
/** 🧮️ The head after a producer added its entries. */
export declare function mergeHeadV1(existing:readonly FleetHeadEntryV1[],fresh:readonly FleetHeadEntryV1[],limit?:number):FleetHeadEntryV1[];
/** 🗄️ The fleet store: blobs by content, heads by key. */
export interface FleetPortV1{
 missing(digests:readonly FleetBlobV1[],signal?:AbortSignal):Promise<readonly FleetBlobV1[]>;
 put(digest:FleetBlobV1,bytes:Uint8Array,signal?:AbortSignal):Promise<void>;
 get(digest:FleetBlobV1,signal?:AbortSignal):Promise<Uint8Array|undefined>;
 putHead(key:string,note:Uint8Array,digests:readonly FleetBlobV1[],signal?:AbortSignal):Promise<void>;
 getHead(key:string,signal?:AbortSignal):Promise<Uint8Array|undefined>;
}
/** 📄️ The documents of the generation store moved between this checkout and the neutral form. */
export interface FleetDocumentsV1{
 neutral(input:{directory:string;extension:string;name:string},signal?:AbortSignal):Promise<{hash:string;bytes:Uint8Array}|undefined>;
 install(input:{directory:string;extension:string;bytes:Uint8Array},signal?:AbortSignal):Promise<string|undefined>;
}
export type FleetProgressV1=(row:{phase:"fleet";done:number;total:number})=>unknown;
export interface FleetFetchOwnersResultV1{readonly wanted:number;readonly fetched:number;readonly absent:number;readonly stale:number;readonly invalid:number;readonly paused?:true}
export interface FleetPublishOwnersResultV1{readonly wanted:number;readonly records:number;readonly sent:number;readonly skipped:number;readonly unchanged:number;readonly paused?:true}
export type FleetSliceRequestV1=Readonly<{arguments?:readonly string[];tool?:string;graphPolicy?:string}>;
/** 🛰️ The exchange of owner records with the fleet store. */
export interface FleetExchangeV1{
 fetchOwners(input:{identity:string;names:Iterable<string>;holds:(record:OwnerRecordV1)=>boolean;records:Pick<OwnerRecordStoreV1,"put"|"nextSeq">;signal?:AbortSignal;progress?:FleetProgressV1}):Promise<FleetFetchOwnersResultV1>;
 publishOwners(input:{identity:string;names:Iterable<string>;records:Pick<OwnerRecordStoreV1,"heads">;signal?:AbortSignal;progress?:FleetProgressV1}):Promise<FleetPublishOwnersResultV1>;
 fetchParts(input:{identity:string;env:string;tree:string;parts:Pick<PartRecordStoreV1,"newest"|"put"|"nextSeq">;signal?:AbortSignal}):Promise<{parts:number;absent:number;invalid:number;paused?:true}>;
 publishParts(input:{identity:string;env:string;tree:string;parts:Pick<PartRecordStoreV1,"newest">;signal?:AbortSignal}):Promise<{parts:number;sent:number;paused?:true}>;
 fetchSlice(input:{identity:string;tree:string;request:FleetSliceRequestV1;signal?:AbortSignal}):Promise<Uint8Array|undefined>;
 publishSlice(input:{identity:string;tree:string;request:FleetSliceRequestV1;bytes:Uint8Array;signal?:AbortSignal}):Promise<boolean>;
 readonly platform:string;
 readonly upload:boolean;
 paused():boolean;
}
export declare function createFleetExchangeV1(input:{port:FleetPortV1;documents:FleetDocumentsV1;platform:string;upload?:boolean;now?:()=>number;say?:(key:FleetMessageKeyV1,fields:Readonly<Record<string,string|number>>)=>void}):FleetExchangeV1;
/** 🚰️ The background publisher of one machine. */
export interface FleetPublisherV1{schedule(names:Iterable<string>):void;idle():Promise<void>}
export declare function createFleetPublisherV1(input:{exchange:FleetExchangeV1;records:Pick<OwnerRecordStoreV1,"heads">;identity:()=>Promise<string>;signal?:AbortSignal;batch?:number}):FleetPublisherV1;
