import type {BuildGraphOptionalPublicationRefusalV1} from "../🟨️.mjs";
/** 🧾️ Describes closed retained usage without exporting a database type. */
export interface BuildGraphOptionalLedgerStateV1{readonly version:1;readonly root:string;readonly maximumBytes:number;readonly usedBytes:number;readonly dirty:boolean}
/** 📒️ Serializes only actual optional publication, retaining dirty recovery across crashes. */
export interface BuildGraphOptionalLedgerV1{readonly opening:BuildGraphOptionalLedgerStateV1;observe():BuildGraphOptionalLedgerStateV1;recount(onDecline?:(reason:BuildGraphOptionalPublicationRefusalV1)=>void):BuildGraphOptionalLedgerStateV1|false;publish(plan:{readonly peakBytes:number;readonly retainedDeltaBytes:number},write:()=>void,onDecline?:(reason:BuildGraphOptionalPublicationRefusalV1)=>void):boolean;retire(write:()=>void):number;close():void}
/** 🗃️ Opens a finite system transaction against its caller's original physical inventory. */
export function openBuildGraphOptionalLedgerV1(options:{readonly image:import("@semio-tech/process/artifacts/native-build/storage/platform/contract").NativeImageStorageV1;readonly control:import("@semio-tech/process/leases").ResourceLeaseControl;readonly leaseDirectory:string;readonly maximumBytes:number;readonly minimumAvailableBytes:number}):Promise<BuildGraphOptionalLedgerV1>;
