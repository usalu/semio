import {randomBytes} from "node:crypto";
import {rmSync} from "node:fs";
import {join} from "node:path";
import {createCargoInvocationObservationV1,publishCargoInvocationObservationV1} from "./🧾️observation/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {refuseProcessV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📖️texts/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {verifyCargoGeneratedSourcesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🦀️compiler/🟦️.ts";
import type {DeferredCargoSourcesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import type {CargoCompilationGraphV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts";
import { refuseLibraryProcessV1 } from "../../📖️texts/🟦️.ts";

/** 🔬️ Selects the command whose generated Rust Source awaits the compiler's attestation: JSON compiler messages are appended once before any `--`, since only they carry the build-script output directory and the dep-info that attest it. A human-readable message format cannot attest and is refused.
 * @see https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages */
export function cargoAttestingCommandV1(command:readonly string[]):readonly string[]{
 const end=command.indexOf("--"),head=end<0?command:command.slice(0,end),tail=end<0?[]:command.slice(end),formats=head.flatMap((argument,index)=>argument==="--message-format"?[head[index+1]??""]:argument.startsWith("--message-format=")?[argument.slice(17)]:[]);
 if(!formats.length)return[...head,"--message-format=json-render-diagnostics",...tail];
 const bad=formats.find(format=>!format.split(",").some(part=>part==="json"||part==="json-render-diagnostics"));if(bad!==undefined)throw refuseProcessV1("refused","source.generated-needs-json-messages",{format:bad});
 return command;
}

/** 👁️ One Cargo invocation whose JSON compiler messages are collected inside the owned build and Cargo home roots. */
export type CargoObservedInvocationV1=Readonly<{observer:ReturnType<typeof createCargoInvocationObservationV1>;args:readonly string[];builtAtMs:number;buildDirectory:string;cargoHome:string}>;

/** 👁️ Starts observing the exact command about to run; the roots come from the owned compiler environment. */
export function observeCargoInvocationV1(command:readonly string[],environment:Readonly<Record<string,string|undefined>>,storageRoot:string):CargoObservedInvocationV1{
 if(!environment.CARGO_BUILD_BUILD_DIR||!environment.CARGO_HOME)throw refuseLibraryProcessV1("invalid","cargo.owned-cargo-provenance-roots-required");
 return{observer:createCargoInvocationObservationV1(),args:Object.freeze([...command]),builtAtMs:Date.now(),buildDirectory:requireNativeStoragePathV1(storageRoot,environment.CARGO_BUILD_BUILD_DIR),cargoHome:requireNativeStoragePathV1(storageRoot,environment.CARGO_HOME)};
}

/** 🧾️ Writes the completed-invocation receipt of one successful observed run; generated Rust Source deferred by Source admission is verified against it before it is published, then the receipt is consumed (or removed without a consumer). */
export async function attestCargoInvocationV1(input:Readonly<{observed:CargoObservedInvocationV1;manifest:string;cwd:string;workspace:string;captureDirectory:string;storageRoot:string;graph?:CargoCompilationGraphV1;deferred:DeferredCargoSourcesV1;control:ResourceLeaseControl;recheck:()=>Promise<void>;consume?:(path:string,control:ResourceLeaseControl)=>Promise<void>}>):Promise<void>{
 const {observed,control,deferred,graph}=input,receipt=requireNativeStoragePathV1(input.storageRoot,join(input.captureDirectory,"cargo-provenance-"+randomBytes(16).toString("hex")+".json"));
 const [{CurrentPhysicalOwnerV1},{cargoProvenancePhysicalControlV1,writeCompletedCargoInvocationProvenanceV1}]=await Promise.all([import("../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts")]);
 const physical=()=>new CurrentPhysicalOwnerV1(input.workspace,cargoProvenancePhysicalControlV1({cancelled:()=>control.signal.aborted,remainingMs:()=>control.remainingMilliseconds(),onProgress:()=>{checkResourceLeaseControl(control);}}));
 await publishCargoInvocationObservationV1(observed.observer,0,async rows=>{await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest:input.manifest,cwd:input.cwd,command:"cargo",args:observed.args,buildDirectory:observed.buildDirectory,builtAtMs:observed.builtAtMs,status:0,cancelled:false,units:rows.units,buildScripts:rows.buildScripts},new Map(),observed.cargoHome,physical,{signal:control.signal},undefined,async staged=>{if(graph&&deferred.size>0)await verifyCargoGeneratedSourcesV1(graph,deferred,staged.units,rows.buildScripts,input.storageRoot,control);});return receipt;},async path=>{checkResourceLeaseControl(control);await input.recheck();if(input.consume)await input.consume(path,control);else rmSync(path,{force:true});checkResourceLeaseControl(control);});
}
