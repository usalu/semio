import type {CargoCompilerInputsPortV1} from "../../../📦️artifacts/🏗️native-build/📥️inputs/🟦️.ts";
import { defineScriptProviderV1, loadScriptProviderV1 } from "../../../🔌️providers/🟦️.ts";
import type { ScriptInvocation } from "../../../🧭️routing/📥️invocation/🟦️.ts";
import type { ResourceLeaseControl } from "../../../🔒️leases/🟦️.ts";
import type { CargoArtifactBuildOptionsV1, CargoArtifactPlanV1 } from "../../../📦️artifacts/🏗️native-build/🟦️.ts";
import type { NativeStorageReservationV1 } from "../../../📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type { CargoSourceBoundaryPolicyV1 } from "../../../📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import type { BuildMode } from "../../../🏗️build/🎚️mode/🟦️.ts";
import type { ExactCargoLawOptions, ExactCargoLawReceipt } from "../🎯️exact/🟦️.ts";

/** 📨️ Carries one exact Cargo law request; the provider completes it with its selected preparation, storage and source authority. */
export type ExactCargoLawRequestV1 = Omit<ExactCargoLawOptions, "storage" | "sourceBoundary" | "leaseDirectory" | "manifestPaths" | "cargoTargetDir" | "artifactDir" | "cancelled"> & Readonly<{ manifestPath?: string; manifestPaths?: Readonly<Record<string, string>>; sourceRoot?: string }>;
/** 🔨️ Carries one Cargo artifact production request; the provider completes it with its selected storage, source and network authority. */
export type CargoArtifactBuildRequestV1 = Omit<CargoArtifactBuildOptionsV1, "storage" | "sourceBoundary" | "maximumObservationBytes" | "withCargoInputs" | "scheduler"> & Readonly<{ invocation: ScriptInvocation; producer: "artifact" | "descriptor-emitter"; sourceRoot?: string; artifactSourceCut?:unknown; artifactLaneOrdinary?:unknown }>;

/** 🏪️ Exposes the bounded compiler store a provider holds open for one operation. */
export type CompilerStoreViewV1 = Readonly<{ control: ResourceLeaseControl; root: string; buildDirectory: string; captureDirectory: string; storage: NativeStorageReservationV1; sourceBoundary: CargoSourceBoundaryPolicyV1; withCargoInputs: CargoCompilerInputsPortV1; environment: Readonly<Record<string, string | undefined>> }>;

/** 🧾️ Describes the actual pinned executable bytes held by the publication reader. */
export type PublishedCargoExecutableReceiptV1=Readonly<{version:1;name:string;digest:string;bytes:number;permissions:number}>;
/** 📦️ Exposes the pinned executable and its actual receipt only during the reader callback. */
export type PublishedCargoExecutableV1=Readonly<{path:string;receipt:PublishedCargoExecutableReceiptV1;environment:Readonly<Record<string,string|undefined>>}>;

/** 🔌️ Admits and runs Cargo compiler work (exact commands, package tests, exact laws, artifact production) under the authority an issuing parent selected for the whole script process. */
export interface CargoAdmissionProviderV1 {
  runCommand(invocation: ScriptInvocation, phaseControl: ResourceLeaseControl, workspace: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, maximumMilliseconds: number, emit?: boolean, store?: "shared" | "isolated"): Promise<void>;
  runPackageTests(packages: string[], cwd: string, invocation: ScriptInvocation, extraArgs?: string[], environment?: Readonly<Record<string, string | undefined>>): Promise<void>;
  profileSelectors(workspace: string, manifest: string, mode: BuildMode, operation: "test" | "clippy"): readonly string[];
  runExactLaws(request: ExactCargoLawRequestV1): Promise<readonly ExactCargoLawReceipt[]>;
  buildArtifacts(manifest: string, args: string[], root: string, request: CargoArtifactBuildRequestV1): Promise<void>;
  withArtifactPlan<T>(manifest:string,args:string[],root:string,request:CargoArtifactBuildRequestV1,purpose:"inspect"|"produce",body:(plan:CargoArtifactPlanV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>;
  withPublishedExecutable<T>(manifest:string,name:string,workspace:string,mode:BuildMode,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(artifact:PublishedCargoExecutableV1,control:ResourceLeaseControl)=>Promise<T>,options?:Readonly<{sourceRoot?:string}>):Promise<T>;
  withCompilerStore<T>(workspace: string, mode: BuildMode, control: ResourceLeaseControl, environment: Readonly<Record<string, string | undefined>>, body: (store: CompilerStoreViewV1, control: ResourceLeaseControl) => Promise<T>): Promise<T>;
}

/** 🧷️ Names the port and the exact functions its implementation must expose. */
export const CARGO_ADMISSION_PROVIDER_V1 = defineScriptProviderV1<CargoAdmissionProviderV1>("cargo-admission", ["runCommand", "runPackageTests", "profileSelectors", "runExactLaws", "buildArtifacts", "withArtifactPlan", "withCompilerStore", "withPublishedExecutable"]);
const provider = (): Promise<CargoAdmissionProviderV1> => loadScriptProviderV1(CARGO_ADMISSION_PROVIDER_V1);

/** 🦀️ Runs one exact Cargo command under the issued compiler admission, failing on a nonzero status. */
export async function runAdmittedCargoCommandV1(invocation: ScriptInvocation, phaseControl: ResourceLeaseControl, workspace: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, maximumMilliseconds: number, emit?: boolean, store?: "shared" | "isolated"): Promise<void> {
  return (await provider()).runCommand(invocation, phaseControl, workspace, args, cwd, environment, maximumMilliseconds, emit, store);
}
/** 📦️ Runs the tests of named packages after the provider selected and prepared their workspaces. */
export async function runAdmittedCargoPackageTestsV1(packages: string[], cwd: string, invocation: ScriptInvocation, extraArgs?: string[], environment?: Readonly<Record<string, string | undefined>>): Promise<void> {
  return (await provider()).runPackageTests(packages, cwd, invocation, extraArgs, environment);
}
/** 🎚️ Renders the inline Cargo profile selectors of one operation on the workspace owning a manifest. */
export async function admittedCargoProfileSelectorsV1(workspace: string, manifest: string, mode: BuildMode, operation: "test" | "clippy", environment: Readonly<Record<string, string | undefined>> = process.env): Promise<readonly string[]> {
  return (await loadScriptProviderV1(CARGO_ADMISSION_PROVIDER_V1, environment)).profileSelectors(workspace, manifest, mode, operation);
}
/** 🎯️ Runs exact Cargo laws under the issued compiler admission. */
export async function runAdmittedExactCargoLawsV1(request: ExactCargoLawRequestV1): Promise<readonly ExactCargoLawReceipt[]> {
  return (await provider()).runExactLaws(request);
}
/** 🏭️ Produces and captures Cargo artifacts under the issued compiler admission. */
export async function buildAdmittedCargoArtifactsV1(manifest: string, args: string[], root: string, request: CargoArtifactBuildRequestV1): Promise<void> {
  return (await provider()).buildArtifacts(manifest, args, root, request);
}
/** 🗄️ Holds the bounded compiler store open while the body captures one owned compiler operation. */
export async function withAdmittedCompilerStoreV1<T>(workspace: string, mode: BuildMode, control: ResourceLeaseControl, environment: Readonly<Record<string, string | undefined>>, body: (store: CompilerStoreViewV1, control: ResourceLeaseControl) => Promise<T>): Promise<T> {
  return (await provider()).withCompilerStore(workspace, mode, control, environment, body);
}

/** 📋️ Keeps genuine native input and Source custody live throughout one planned operation. */
export async function withAdmittedCargoArtifactPlanV1<T>(manifest:string,args:string[],root:string,request:CargoArtifactBuildRequestV1,purpose:"inspect"|"produce",body:(plan:CargoArtifactPlanV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{return (await provider()).withArtifactPlan(manifest,args,root,request,purpose,body);}

/** 👓️ Holds the original published executable and its shared publication reader until consumption settles. */
export async function withAdmittedPublishedCargoExecutableV1<T>(manifest:string,name:string,workspace:string,mode:BuildMode,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(artifact:PublishedCargoExecutableV1,control:ResourceLeaseControl)=>Promise<T>,options?:Readonly<{sourceRoot?:string}>):Promise<T>{
 return (await provider()).withPublishedExecutable(manifest,name,workspace,mode,invocation,control,body,options);
}
