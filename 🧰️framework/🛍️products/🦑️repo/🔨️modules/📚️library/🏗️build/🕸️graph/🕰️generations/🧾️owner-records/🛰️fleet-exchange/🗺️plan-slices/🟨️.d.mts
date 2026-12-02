import type {GenerationFilePortV1} from "../../../🟨️.mjs";
import type {FleetExchangeV1} from "../🟨️.mjs";
/** 🗜️ The neutral encoding of a plan graph. */
export declare function createSliceCodecV1(input:{neutralize:(text:string)=>string;expand:(text:string)=>string}):Readonly<{encode(slice:{readonly graph:unknown}):Uint8Array;decode(bytes:Uint8Array):{graph:unknown}}>;
/** 🌳️ The fingerprints of the tree a machine can state from its generation store, most specific first. */
export declare function fleetTreesOfStoreV1(input:{fs:GenerationFilePortV1;root:string;identity:()=>Promise<string>;platform:string;code:string;signal?:AbortSignal}):Promise<string[]>;
/** 🗺️ Serves the plan graph of a current request from the fleet. */
export declare function withFleetSliceV1<C,R extends {readonly graphPolicy?:string;readonly arguments?:readonly string[];readonly tool?:string;readonly signal?:AbortSignal},S extends {readonly graph:unknown}>(loadSlice:(control:C,request:R)=>Promise<S>,input:{exchange:Pick<FleetExchangeV1,"fetchSlice"|"publishSlice"|"upload">;identity:()=>Promise<string>;treesOf:(options?:{signal?:AbortSignal})=>Promise<readonly string[]|undefined>;codec:{encode(slice:{readonly graph:unknown}):Uint8Array;decode(bytes:Uint8Array):{graph:unknown}}}):((control:C,request:R)=>Promise<S>)&{idle():Promise<void>};
