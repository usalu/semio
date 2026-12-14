import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeImageAttachCommandV1,withNativeImageAttachAdmissionV1} from "../../../🍎️image/🚪️attach-admission/🟦️.ts";
import {readNativeImageInformationV1} from "../../../🍎️image/📥️information/🟦️.ts";
import {retireInitialNativeMountedPublicationMetadataV1} from "../../../📤️publication/🎛️owner/🌅️initial/🟦️.ts";
import storageSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import mountSchema from "../../../🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json" with {type:"json"};
import type {NativeStoragePublicationOperationsV1} from "../../📋️contract/🔌️operations/🟦️.ts";
import {mountedImageGeometryV1} from "../📐️geometry/🟦️.ts";

/** 📤️ Answers the publication questions of a kernel-mounted image: its receipt is the storage root `ImageReceipt`, the mounted volume answers for its own used bytes, the kernel inventory comes from the image tooling and the attach command is admitted before it runs. */
export const mountedImagePublicationOperationsV1:NativeStoragePublicationOperationsV1=Object.freeze<NativeStoragePublicationOperationsV1>({
 receiptViolations:receipt=>validateJsonSchemaSubset(storageSchema.definitions.ImageReceipt,receipt,storageSchema,[mountSchema]),
 namespace:()=>Object.freeze({receipt:"image.json",root:"m",volume:undefined}),
 freshUsedBytes:async(root,_maximumPhysicalBytes,signal)=>{signal.throwIfAborted();return mountedImageGeometryV1.usedBytes(root);},
 fundingEnvelopeBytes:()=>undefined,
 information:readNativeImageInformationV1,
 runtimeEntry:()=>undefined,
 commandAdmitted:nativeImageAttachCommandV1,
 withCommandAdmission:(request,run)=>withNativeImageAttachAdmissionV1(request,run),
 envelope:undefined,
 retireInitialMetadata:retireInitialNativeMountedPublicationMetadataV1
});
