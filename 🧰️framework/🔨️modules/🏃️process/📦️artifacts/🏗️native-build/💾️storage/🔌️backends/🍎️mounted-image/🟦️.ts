import {mountedImagePublicationOperationsV1} from "./📤️publication/🟦️.ts";
import {openNativeImageStorageV1,withNativeImageStorageV1,retireNativeImageStorageV1,retireNativeImageStorageWithWriterV1} from "../../🍎️image/🟦️.ts";
import {openPersistentNativeExistingImageV1,capturePersistentNativeImageCleanupV1,capturePersistentNativeProtectedMaintenanceV1,capturePersistentNativeProtectedParentV1,requirePersistentNativeImageCloseV1,retirePersistentNativeFundedChildV1,resumePersistentNativeFundedChildV1,requirePersistentNativeFundedRetirementCompletionV1,finishPersistentNativeFundedChildV1,withPersistentNativeRecoveredMountedChildV1,withPersistentNativeChildStorageV1,withPersistentNativeDisposableChildStorageV1,withPersistentNativeFundedChildStorageV1,withPersistentNativeImageCleanupReadV1,withPersistentNativeMaintenanceChildStorageV1} from "../../🧹️cleanup/🎛️command/🟦️.ts";
import type {NativeImageStorageV1} from "../../🌐️platform/📋️contract/🟦️.ts";
import {bindNativeStorageOperationsV1,type NativeStorageOperationsV1} from "../📋️contract/🟦️.ts";
import "./📐️geometry/🟦️.ts";
import {persistentFundedRetirementPendingV1} from "../../🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.ts";

/** 🍎️ Routes the storage operations to the kernel-mounted image of macOS; the only adapter that reaches the image tooling. */
export const mountedImageStorageOperationsV1:NativeStorageOperationsV1=Object.freeze<NativeStorageOperationsV1>({
 publication:mountedImagePublicationOperationsV1,
 open:openNativeImageStorageV1,
 openExisting:openPersistentNativeExistingImageV1,
 withStorage:(options,run)=>withNativeImageStorageV1(options,(image,control)=>run(image as NativeImageStorageV1,control)),
 retire:retireNativeImageStorageV1,
 retireWithWriter:retireNativeImageStorageWithWriterV1,
 captureCleanup:capturePersistentNativeImageCleanupV1,
 withCleanupRead:withPersistentNativeImageCleanupReadV1,
 requireClose:requirePersistentNativeImageCloseV1,
 withChild:withPersistentNativeChildStorageV1,
 withMaintenanceChild:withPersistentNativeMaintenanceChildStorageV1,
 withDisposableChild:withPersistentNativeDisposableChildStorageV1,
 withFundedChild:withPersistentNativeFundedChildStorageV1,
 withFundedMountedChild:withPersistentNativeFundedChildStorageV1,
 withRecoveredMountedChild:withPersistentNativeRecoveredMountedChildV1,
 retireFundedChild:retirePersistentNativeFundedChildV1,
 fundedRetirementPending:persistentFundedRetirementPendingV1,
 resumeFundedChild:resumePersistentNativeFundedChildV1,
 requireFundedRetirementCompletion:requirePersistentNativeFundedRetirementCompletionV1,
 finishFundedChild:finishPersistentNativeFundedChildV1,
 captureProtectedParent:capturePersistentNativeProtectedParentV1,
 captureProtectedMaintenance:capturePersistentNativeProtectedMaintenanceV1
});
bindNativeStorageOperationsV1("mounted-image",mountedImageStorageOperationsV1);
