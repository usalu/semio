import {AsyncLocalStorage} from "node:async_hooks";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import schema from "../../../../../💾️state/🧬️schema/🔣️.json" with {type:"json"};
import type {ResourceLeaseControl} from "../../../../../🔒️leases/🟦️.ts";
import {requireIssuedResourceControlRefinementV1} from "../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readNativeStorageReservationPolicyV1,requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../../🟦️.ts";
import {readNativePlatformImageBackingV1,requireNativePlatformImageV1,type NativeImageStorageV1} from "../🟦️.ts";

const policy=schema.definitions.Policy.const,digest=createHash("sha256").update(JSON.stringify(policy)).digest("hex"),contexts=new AsyncLocalStorage<Readonly<{parent:NativeImageStorageV1;charge:NativeStorageReservationV1;control:ResourceLeaseControl;live:boolean}>>();
/** 🔐️ Holds the exact charged development-state child authority only during its original parent operation. */
export async function withNativePersistentStateChildAuthorityV1<T>(parent:NativeImageStorageV1,charge:NativeStorageReservationV1,control:ResourceLeaseControl,body:()=>Promise<T>):Promise<T>{
 requireNativePlatformImageV1(parent,control);requireNativeStorageReservationV1(charge,control);const envelope=readNativeStorageReservationPolicyV1(charge,control),row=charge.allocation;
 if(envelope.root!==parent.root||envelope.capacityBytes!==parent.maximumPhysicalBytes||row.kind!=="persistent-state"||row.owner!==policy.owner+":"+digest||row.bytes!==policy.chargeBytes||row.phase==="retiring"||typeof body!=="function")throw Error("Exact persistent state child charge required");
 const backing=await readNativePlatformImageBackingV1(parent,control);if(backing.identity!==charge.backing.identity||backing.root!==charge.backing.root||backing.maximumPhysicalBytes!==charge.backing.maximumPhysicalBytes)throw Error("Exact persistent state parent backing required");await charge.recheck();const scope={parent,charge,control,live:true};return contexts.run(scope,async()=>{try{return await body();}finally{scope.live=false;await charge.recheck();}});
}
/** 🛂️ Accepts only the live scoped state charge and its one authored nested child envelope. */
export function isNativePersistentStateChildV1(parent:NativeImageStorageV1,options:Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number;control:ResourceLeaseControl}>):boolean{
 const scope=contexts.getStore();if(!scope)return false;if(!scope.live)throw Error("Live persistent state child authority required");if(scope.parent!==parent||options.directory!==join(resolve(parent.root),policy.directory))return false;requireIssuedResourceControlRefinementV1(scope.control,options.control);requireNativeStorageReservationV1(scope.charge,options.control);const envelope=readNativeStorageReservationPolicyV1(scope.charge,scope.control);
 if(options.directory!==join(resolve(parent.root),policy.directory)||options.leaseDirectory!==envelope.leaseDirectory||options.filesystemBytes!==policy.filesystemBytes||options.maximumPhysicalBytes!==policy.maximumBackingBytes)throw Error("Exact persistent state child envelope required");return true;
}
