import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeDirectoryProtocolV1,nativeDirectoryUsageV1,observeNativeDirectoryStateV1,readNativeDirectoryAnchorFileV1} from "../../../📁️directory/🟦️.ts";
import {nativeDirectoryRuntimeEntryV1} from "../../../📁️directory/📜️script.ts";
import {nativeStorageFundingDirectoryEnvelopeV1} from "../../../💰️funding/🔁️replacement/📋️model/🟦️.ts";
import {nativeDirectoryEnvelopeInitialMetadataV1,captureNativeDirectoryEnvelopeRecoveryV1,requireNativeDirectoryEnvelopeIntentV1,currentNativeDirectoryEnvelopeWitnessV1,prepareNativeDirectoryEnvelopePublicationV1,commitNativeDirectoryEnvelopePublicationV1,reconcileNativeDirectoryEnvelopeCleanupV1,readNativeDirectoryEnvelopePublicationV1,finishNativeDirectoryEnvelopePublicationV1} from "../../../📤️publication/🎛️owner/⚓️envelope/🟦️.ts";
import fixedSchema from "../../../🧱️fixed/🧬️schema/🔣️.json" with {type:"json"};
import mountSchema from "../../../🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json" with {type:"json"};
import type {NativeStoragePublicationOperationsV1} from "../../📋️contract/🔌️operations/🟦️.ts";

/** 📤️ Answers the publication questions of a directory partition: its receipt is the fixed `ImageReceipt` of the host that wrote it, the bounded shared tree measurement answers for its used bytes, the declared envelope funds its capacity, it keeps a durable envelope beside the backing and it has no kernel image inventory, attach command or initial mounted metadata. */
export const directoryPartitionPublicationOperationsV1:NativeStoragePublicationOperationsV1=Object.freeze<NativeStoragePublicationOperationsV1>({
 receiptViolations:(receipt,options)=>{
  const violations=validateJsonSchemaSubset(fixedSchema.definitions.ImageReceipt,receipt,fixedSchema,[mountSchema]);
  return options?.host===true&&violations.length===0&&(receipt as {platform?:string}).platform!==process.platform?["platform"]:violations;
 },
 namespace:()=>{const protocol=nativeDirectoryProtocolV1();return Object.freeze({receipt:protocol.receipt,root:protocol.root,volume:protocol.volume});},
 freshUsedBytes:(root,maximumPhysicalBytes,signal)=>nativeDirectoryUsageV1(root,maximumPhysicalBytes).fresh(signal),
 fundingEnvelopeBytes:(directory,policy)=>nativeStorageFundingDirectoryEnvelopeV1(readNativeDirectoryAnchorFileV1(directory),observeNativeDirectoryStateV1(directory),policy),
 information:()=>Promise.reject(Error("Kernel image inventory unavailable on the directory partition")),
 runtimeEntry:nativeDirectoryRuntimeEntryV1,
 commandAdmitted:()=>false,
 withCommandAdmission:(request,run)=>run(request.signal),
 envelope:Object.freeze({
  initialMetadata:nativeDirectoryEnvelopeInitialMetadataV1,
  captureRecovery:captureNativeDirectoryEnvelopeRecoveryV1,
  requireIntent:requireNativeDirectoryEnvelopeIntentV1,
  currentWitness:currentNativeDirectoryEnvelopeWitnessV1,
  prepare:prepareNativeDirectoryEnvelopePublicationV1,
  commit:commitNativeDirectoryEnvelopePublicationV1,
  reconcileCleanup:reconcileNativeDirectoryEnvelopeCleanupV1,
  read:readNativeDirectoryEnvelopePublicationV1,
  finish:finishNativeDirectoryEnvelopePublicationV1
}),
 retireInitialMetadata:()=>Promise.resolve()
});
