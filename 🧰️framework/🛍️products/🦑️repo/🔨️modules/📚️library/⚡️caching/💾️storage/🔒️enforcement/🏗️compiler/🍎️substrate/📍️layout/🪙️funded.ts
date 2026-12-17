import {join} from "node:path";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl,ResourceLeaseWriterProofV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {NativeStorageReservationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {NATIVE_STORAGE_SIBLING_V1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1} from "../🟦️.ts";
import {selectFundedDarwinSubstrateV1} from "../🌱️birth/🧾️receipt/🟦️.ts";
import {requireDarwinFundedCompilerLayoutV1} from "./🟦️.ts";

/** 📍️ Projects the compiler child of a live funded Native sibling without issuing mount or storage custody. */
export async function projectFundedDarwinCompilerPlacementV1(invocation:ScriptInvocation,reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,control:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1):Promise<Readonly<{version:1;allocation:string;childDirectory:string;mountPoint:string;compilerDirectory:string}>>{
 requireIssuedResourceControlInvocationV1(issuance,invocation);requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlRefinementV1(issuance,control);
 const child=reservation.allocation.child;if(!child)throw Error("Exact funded compiler child required");
 const selected=await selectFundedDarwinSubstrateV1(reservation,issuance,control,writer,{directory:child.directory,purpose:DARWIN_RUST_COMPILER_SUBSTRATE_V1.purpose});
 const mountPoint=join(child.directory,NATIVE_STORAGE_SIBLING_V1.mountDirectory),compilerDirectory=join(mountPoint,"r");
 requireDarwinFundedCompilerLayoutV1({version:1,parentRoot:reservation.backing.root,childDirectory:child.directory,compilerDirectory});
 requireIssuedResourceControlInvocationV1(control,invocation);
 return Object.freeze({version:1,allocation:selected.allocation,childDirectory:child.directory,mountPoint,compilerDirectory});
}
