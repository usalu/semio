import type {OwnerRecordStoreV1} from "../🟨️.mjs";
import type {PartRecordStoreV1} from "../🌐️part-records/🟨️.mjs";
import type {EnvPinStoreV1} from "../📌️env-pins/🟨️.mjs";
/** 🔌️ The owner records of one generation store. */
export declare function createOwnerRecordsWiringV1(input:{fs:any;root:string;implementation:string;implementationOf?:(row:any)=>string;language:"en"|"de";write?:(line:string)=>void;now?:()=>number;by?:string}):Readonly<{records:OwnerRecordStoreV1;pins:EnvPinStoreV1;parts:PartRecordStoreV1;onWave:(wave:{owners:Readonly<Record<string,any>>;names:Iterable<string>;env:{digest:string;parts?:Record<string,unknown>};signal?:AbortSignal})=>Promise<unknown>;wrap:<T extends object>(engine:T)=>T}>;
