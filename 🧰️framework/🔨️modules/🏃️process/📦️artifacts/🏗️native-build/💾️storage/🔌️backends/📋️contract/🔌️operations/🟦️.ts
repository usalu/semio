import type {NativeFundedImageStageV1,NativeFundedImageMountedVerificationV1} from "../../../🧹️cleanup/♻️retirement/📋️contract/🟦️.ts";
import type {ResourceLeaseControl,ResourceLeaseWriterProofV1} from "../../../../../../🔒️leases/🟦️.ts";
import type {AcceptedPhysicalCleanupV1} from "../../../../../../🧭️routing/📥️invocation/🏃️process/🧹️cleanup/🟦️.ts";
import type {NativeFixedPlatformOptionsV1} from "../../../🔌️port/🟦️.ts";
import type {NativeImageBorrowerV1} from "../../../📥️borrower/🟦️.ts";
import type {RuntimeEntryDeclarationV1} from "../../../../../../🎛️owned-execution/📥️capture/🚪️entry/🟦️.ts";
import type {NativeImagePublicationRequestV1} from "../../../📤️publication/🟦️.ts";
import type {NativeImagePublicationWitnessV1} from "../../../📤️publication/📚️witness/🟦️.ts";
import type {NativeStorageChildRequestV1,NativeStoragePolicyV1} from "../../../📜️journal/🟦️.ts";
import type {NativeImageMaintenanceCustodyV1,NativeImageRetirementRequestV1,NativeImageStorageV1,NativePlatformRecomputableRetirementV1,NativeProtectedMaintenanceProviderV1,NativeProtectedParentReadV1,NativeStorageCleanupV1,NativeStorageReservationV1,NativeStorageChildFundingV1,NativeImageCleanupReadV1,NativeImageRetainedCleanupV1,NativeDisposableImageV1} from "../../../📋️contract/🟦️.ts";

/** 📐️ The volume measurements one backend answers for its own backing file and mount root; the neutral helpers dispatch here by the backing file they are asked about. */
export interface NativeStorageGeometryV1{
 attached(image:string,root:string):boolean;
 filesystemBytes(root:string,declared:number):number;
 usedBytes(root:string):number;
 space(root:string,declared:number):Readonly<{bsize:number;bavail:number}>;
 freshSpace(root:string,declared:number,signal:AbortSignal):Promise<Readonly<{bsize:number;bavail:number}>>;
 invalidate():void;
 mountPoint(directory:string,path:string):boolean;
 mountPoints():readonly string[];
 forceDetach(mountPoint:string):void;
 mapped(directories:readonly string[],control:ResourceLeaseControl):Promise<boolean>;
}

declare const publicationEnvelopeBrand:unique symbol;
/** ⚓️ Names only this process's actual publisher and exact durable envelope transition of one backend. */
export type NativeStoragePublicationEnvelopeHandleV1=Readonly<{[publicationEnvelopeBrand]:true}>;
/** 📋️ The data options of one publication: the directory, its lease directory, the declared envelope and the already-issued caller phase. */
export type NativeStoragePublicationOptionsV1=Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number;maximumLogicalBytes:number;control:ResourceLeaseControl}>;
/** ⚓️ The durable envelope steps of a backend whose publication keeps one beside its backing (the directory partition); a backend without it publishes through its kernel image. */
export interface NativeStoragePublicationEnvelopeV1{
 initialMetadata(input:NativeStoragePublicationOptionsV1,value:unknown,control:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1,proof:ResourceLeaseWriterProofV1):Promise<Buffer>;
 captureRecovery(input:NativeStoragePublicationOptionsV1,control:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1,proof:ResourceLeaseWriterProofV1):Promise<Readonly<{handle:NativeStoragePublicationEnvelopeHandleV1;request:NativeImagePublicationRequestV1}>|null>;
 requireIntent(handle:NativeStoragePublicationEnvelopeHandleV1):Promise<Readonly<{directory:string;dev:bigint;ino:bigint}>>;
 currentWitness(handle:NativeStoragePublicationEnvelopeHandleV1):NativeImagePublicationWitnessV1|undefined;
 prepare(input:NativeStoragePublicationOptionsV1,value:unknown,witness:NativeImagePublicationWitnessV1|undefined,control:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1,proof:ResourceLeaseWriterProofV1):Promise<NativeStoragePublicationEnvelopeHandleV1|null>;
 commit(handle:NativeStoragePublicationEnvelopeHandleV1,cleanup?:boolean):Promise<NativeImagePublicationRequestV1["backing"]>;
 reconcileCleanup(handle:NativeStoragePublicationEnvelopeHandleV1):Promise<NativeImagePublicationRequestV1["backing"]|null>;
 read(handle:NativeStoragePublicationEnvelopeHandleV1):Readonly<{baseline:NativeImagePublicationWitnessV1;backing:NativeImagePublicationRequestV1["backing"]|null}>;
 finish(handle:NativeStoragePublicationEnvelopeHandleV1,witness:NativeImagePublicationWitnessV1):Promise<void>;
}

/** 📤️ What publication asks of one backend: the shape of its receipt beyond the neutral core, the names it reserves beside the backing, how fresh used bytes are read, the capacity its own envelope funds, the kernel's image inventory, the entry its helper runs, the admission of its commands, its durable envelope and the retirement of the metadata of an initial publication. */
export interface NativeStoragePublicationOperationsV1{
 receiptViolations(receipt:unknown,options?:Readonly<{host?:boolean}>):readonly string[];
 namespace():Readonly<{receipt:string;root:string;volume:string|undefined}>;
 freshUsedBytes(root:string,maximumPhysicalBytes:number,signal:AbortSignal):Promise<number>;
 fundingEnvelopeBytes(directory:string,policy:NativeStoragePolicyV1):number|undefined;
 information(directory:string,control:ResourceLeaseControl):Promise<Record<string,unknown>>;
 runtimeEntry():RuntimeEntryDeclarationV1|undefined;
 commandAdmitted(program:string,args:readonly string[]):boolean;
 withCommandAdmission<T>(request:Readonly<{signal:AbortSignal;control?:ResourceLeaseControl}>,run:(signal:AbortSignal)=>Promise<T>):Promise<T>;
 envelope:NativeStoragePublicationEnvelopeV1|undefined;
 retireInitialMetadata(options:NativeStoragePublicationOptionsV1,body:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1,proof:ResourceLeaseWriterProofV1):Promise<void>;
}

declare const fundedRetirementCompletionBrand:unique symbol;
/** 🎟️ The exact privately retained physical completion of a funded child retirement. */
export type NativeFundedRetirementCompletionV1=Readonly<{[fundedRetirementCompletionBrand]:true}>;

/** 🔌️ Every operation the platform facade routes to one backend; both first-party backends implement the same closed list. */
export interface NativeStorageOperationsV1{
 open(options:NativeFixedPlatformOptionsV1):Promise<NativeImageStorageV1>;
 openExisting(options:NativeFixedPlatformOptionsV1,mode:"mounted"|"maintenance"|"remounting"):Promise<NativeImageStorageV1>;
 withStorage<T>(options:NativeFixedPlatformOptionsV1,run:(image:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>,open:(options:NativeFixedPlatformOptionsV1)=>Promise<NativeImageStorageV1>):Promise<T>;
 retire(options:NativeFixedPlatformOptionsV1,request:NativeImageRetirementRequestV1,recomputable?:NativePlatformRecomputableRetirementV1):Promise<boolean>;
 retireWithWriter(options:NativeFixedPlatformOptionsV1,request:NativeImageRetirementRequestV1,proof:ResourceLeaseWriterProofV1):Promise<boolean>;
 captureCleanup(image:NativeImageStorageV1,body:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1):NativeImageRetainedCleanupV1;
 withCleanupRead<T>(token:NativeImageRetainedCleanupV1,body:(read:NativeImageCleanupReadV1)=>Promise<T>):Promise<T>;
 requireClose(image:NativeImageStorageV1):void;
 withChild<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>;
 withRecoveredMountedChild?<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>;
 withRecoveredMountedRetirement?<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,cleanup:NativeStorageCleanupV1,request:NativeStorageChildRequestV1,enrollment:AcceptedPhysicalCleanupV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>;
 withMaintenanceChild<T>(parent:NativeImageStorageV1,custody:NativeImageMaintenanceCustodyV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>;
 withDisposableChild<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl,owner:NativeDisposableImageV1)=>Promise<T>):Promise<T>;
 withFundedChild<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,funding:NativeStorageChildFundingV1,body:(child:NativeImageStorageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>;
 withFundedMountedChild?<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,funding:NativeStorageChildFundingV1,body:(child:NativeImageStorageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl)=>Promise<T>,stage:NativeFundedImageStageV1,verifyMounted:NativeFundedImageMountedVerificationV1):Promise<T>;
 retireFundedChild(image:NativeImageStorageV1,custody:NativeImageMaintenanceCustodyV1,cleanup:NativeStorageCleanupV1,enrollment:AcceptedPhysicalCleanupV1,request:NativeStorageChildRequestV1):Promise<NativeFundedRetirementCompletionV1|void>;
 fundedRetirementPending?(directory:string):boolean;
 resumeFundedChild?(parent:NativeImageStorageV1,options:NativeFixedPlatformOptionsV1,cleanup:NativeStorageCleanupV1,enrollment:AcceptedPhysicalCleanupV1,request:NativeStorageChildRequestV1,phase:"committed"|"retiring"):Promise<NativeFundedRetirementCompletionV1|"present">;
 requireFundedRetirementCompletion?(completion:NativeFundedRetirementCompletionV1,cleanup:NativeStorageCleanupV1,enrollment:AcceptedPhysicalCleanupV1,request:NativeStorageChildRequestV1):Promise<void>;
 finishFundedChild?(parent:NativeImageStorageV1,options:NativeFixedPlatformOptionsV1,cleanup:NativeStorageCleanupV1,enrollment:AcceptedPhysicalCleanupV1,request:NativeStorageChildRequestV1,completion:NativeFundedRetirementCompletionV1):Promise<void>;
 captureProtectedParent(input:NativeFixedPlatformOptionsV1,value:unknown,owner:NativeImageBorrowerV1,proof:ResourceLeaseWriterProofV1):Promise<NativeProtectedParentReadV1>;
 captureProtectedMaintenance(input:NativeFixedPlatformOptionsV1,value:unknown,owner:NativeImageBorrowerV1,proof:ResourceLeaseWriterProofV1):Promise<NativeProtectedMaintenanceProviderV1>;
 publication:NativeStoragePublicationOperationsV1;
}
