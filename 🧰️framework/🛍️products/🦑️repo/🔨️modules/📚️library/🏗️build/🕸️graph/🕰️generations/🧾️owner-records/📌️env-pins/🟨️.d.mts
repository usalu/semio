import type {EnvironmentIndexV1} from "../../🧩️environment-components/🟨️.mjs";
import type {GenerationFilePortV1} from "../../🟨️.mjs";
/** 📼️ The declared limits of environment pins. */
export const ENV_PIN_POLICY_V1:Readonly<{version:1;maximumBytes:number;candidates:number;seqDigits:number;envDigits:number}>;
/** 🧷️ The digest of the observation rows of each listed owner of a decoded fact index. */
export declare function ownerFactDigestsV1(index:{readonly owners:readonly string[];readonly rows:readonly {readonly kind:string;readonly path:string;readonly fact?:unknown}[];readonly classes:readonly {readonly r:readonly number[];readonly o:readonly number[]}[]},names:Iterable<string>,neutral?:(text:string)=>string):Readonly<Record<string,string>>;
/** 📌️ One stored environment pin. */
export interface EnvPinDocumentV1{readonly version:1;readonly kind:"pin";readonly identity:string;readonly env:string;readonly base:number;readonly parts:Readonly<Record<string,unknown>>;readonly facts:Readonly<Record<string,string>>;readonly head:string|null;readonly seq:number;readonly at:number;readonly by:string}
/** 📌️ The pin a stored document stands for. */
export interface PublishedPinV1{readonly environment:string;readonly index:EnvironmentIndexV1;readonly facts:(name:string)=>string|undefined;readonly base:number;readonly identity:string;readonly seq:number}
export declare function pinOfDocumentV1(document:EnvPinDocumentV1):Readonly<PublishedPinV1>|undefined;
/** 🔍️ Admits one stored pin. */
export declare function readEnvPinV1(bytes:Uint8Array):EnvPinDocumentV1;
/** 🗄️ The store of environment pins. */
export interface EnvPinStoreV1{put(input:{manifest:any;identity:string;base:number;facts?:Readonly<Record<string,string>>;head?:string;by:string;signal?:AbortSignal}):Promise<EnvPinDocumentV1|undefined>;newest(options?:{signal?:AbortSignal}):Promise<EnvPinDocumentV1|undefined>;pin(options?:{signal?:AbortSignal}):Promise<Readonly<PublishedPinV1>|undefined>}
export declare function createEnvPinStoreV1(input:{fs:GenerationFilePortV1;root:string;now?:()=>number}):EnvPinStoreV1;
