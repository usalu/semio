import {createHash} from "node:crypto";
import {realpathSync} from "node:fs";
import {isAbsolute,join,relative,resolve} from "node:path";
import {withNativeBuildCompilationTaskV1,type NativeBuildDriverOptionsV1} from "@semio-tech/process/native-release";
import compilerRetentionPolicy from "@semio-tech/process/artifacts/publication/sources/schema.json";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireIssuedResourceControlInvocationV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkoutSnapshotOfV1,requireCheckoutSnapshotRootV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {decodeCargoProvenanceV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {withComponentModelV1} from "../../📦️model/👓️reading/🟦️.ts";
import {readArtifactBytesV1} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {SHIPPED_COMPONENT_MAX_BYTES} from "../../🖨️describe/🏷️component-receipt/🟦️.ts";
import {encodeComponentReceiptV1} from "../../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import type {ComponentReceiptV1} from "@semio-tech/framework/component-receipt";
import {componentStageTargetV1} from "../../🖨️describe/🧩️component-stage/🟦️.ts";

const hash=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");
type Artifact=Readonly<{path:string;sha256:string|null}>;
type RecordV1=Readonly<{status:number|null;cancelled:boolean;units:readonly Readonly<{message:Readonly<Record<string,unknown>>;artifacts:readonly Artifact[]}>[]}>;
/** 🎯 Selects the unique compiler output belonging to the requested component and bytes. */
export function selectComponentCompilerArtifactV1(record:RecordV1,manifest:string,sha256:string):Artifact{
 if(record.status!==0||record.cancelled)throw Error("Successful uncancelled compiler observation required");
 const found=record.units.filter(row=>row.message.manifest_path===manifest).flatMap(row=>row.artifacts.filter(artifact=>artifact.sha256===sha256));
 if(found.length!==1)throw Error("One exact component compiler output required");
 return found[0]!;
}

/** 🔏 Captures the published component's own native compiler observation while both issued owners are held. */
export function captureComponentPassCompilerV1(request:Readonly<{workspace:string;invocation:ScriptInvocation;pluginId:string;cratePath:string;maximumObservationBytes:number;consume:(proof:Readonly<{sourceRoot:string;sourceOrigin:string;sourceDigest:string;manifest:string;provenance:Uint8Array;provenanceSha256:string;componentSha256:string;componentReceiptSha256:string;receipt:ComponentReceiptV1}>)=>Promise<void>}>):Pick<NativeBuildDriverOptionsV1,"consume"|"maximumObservationBytes"|"retainCompilationBytes">{
 const {workspace,invocation,pluginId,cratePath,maximumObservationBytes}=request;
 if(!isAbsolute(workspace)||resolve(workspace)!==workspace||!Number.isSafeInteger(maximumObservationBytes)||maximumObservationBytes<1||typeof request.consume!=="function")throw Error("Finite component capture request required");
 const target=componentStageTargetV1(workspace,join(workspace,cratePath,"Cargo.toml"));
 if(target.pluginId!==pluginId||target.cratePath!==cratePath)throw Error("Exact component capture target required");
 return {maximumObservationBytes,retainCompilationBytes:compilerRetentionPolicy.properties.maximumRetainedCompilationBytes.const,consume:async(outcome,control)=>{
  requireIssuedResourceControlInvocationV1(control,invocation);
  if(outcome.failed.length||!outcome.observations.length||outcome.observations.length!==outcome.compilations.length)throw Error("Complete native compiler observations required");
  await withComponentModelV1(workspace,invocation,{version:1,mode:"release",pluginId,cratePath},control,async model=>{
   const component=await readArtifactBytesV1(model.component,SHIPPED_COMPONENT_MAX_BYTES,control.signal);
   const selection:{value?:Readonly<{capture:typeof outcome.compilations[number]["capture"];sourceRoot:string;sourceDigest:string;manifest:string;provenance:Uint8Array;provenanceSha256:string}>}={};
   try{
    const componentSha256=hash(component),receipt=model.receipt;
    if(componentSha256!==receipt.wasmSha256||component.length!==receipt.wasmBytes)throw Error("Exact held component bytes required");
    const componentReceiptSha256=hash(encodeComponentReceiptV1(receipt));
    for(const row of outcome.observations){
     control.signal.throwIfAborted();
     const captures=outcome.compilations.filter(item=>item.pass===row.pass);
     if(captures.length!==1)throw Error("Unique retained native compiler pass required");
     const observed=await readArtifactBytesV1(row.path,maximumObservationBytes,control.signal),sha256=hash(observed);
     try{await withNativeBuildCompilationTaskV1(captures[0]!.capture,async actual=>{
      if(actual.observationSha256!==sha256||hash(actual.observation)!==sha256)throw Error("Exact retained compiler observation required");
      const record=decodeCargoProvenanceV1(actual.observation),origin=actual.origin;
      if(record.status!==0||record.cancelled||origin.mode!=="release"||record.cwd!==origin.cwd||record.manifest!==origin.manifest||origin.cwd!==origin.workspace||!checkoutSnapshotOfV1(origin.workspace,workspace))throw Error("Exact managed release compiler origin required");
      const source=await requireCheckoutSnapshotRootV1(origin.workspace,workspace),distance=relative(workspace,resolve(workspace,cratePath,"Cargo.toml"));
      if(!distance||isAbsolute(distance)||distance.split(/[\\/]/u).includes(".."))throw Error("Contained component manifest required");
      const manifest=resolve(origin.workspace,distance);
      if(relative(realpathSync(origin.workspace),realpathSync(manifest))!==distance)throw Error("Physical component manifest required");
      const found=record.units.filter(unit=>unit.message.manifest_path===manifest).flatMap(unit=>unit.artifacts.filter(artifact=>artifact.sha256===componentSha256));
      if(!found.length)return;
      const artifact=selectComponentCompilerArtifactV1(record,manifest,componentSha256),blob=actual.files.get("blobs/"+artifact.sha256);
      if(!blob||blob.sha256!==componentSha256||blob.byteLength!==component.length)throw Error("Exact retained compiler component blob required");
      if(selection.value)throw Error("One native pass for the component required");
      selection.value={capture:captures[0]!.capture,sourceRoot:origin.workspace,sourceDigest:source.digest,manifest,provenance:Uint8Array.from(observed),provenanceSha256:sha256};
      await actual.recheck();
     });}finally{observed.fill(0);}
    }
    const proof=selection.value;
    if(!proof)throw Error("One native pass for the component required");
    try{await withNativeBuildCompilationTaskV1(proof.capture,async actual=>{
     if(actual.observationSha256!==proof.provenanceSha256||hash(actual.observation)!==proof.provenanceSha256)throw Error("Exact retained compiler observation required");
     await model.recheck();
     await request.consume(Object.freeze({sourceRoot:proof.sourceRoot,sourceOrigin:workspace,sourceDigest:proof.sourceDigest,manifest:proof.manifest,provenance:proof.provenance,provenanceSha256:proof.provenanceSha256,componentSha256,componentReceiptSha256,receipt}));
     await actual.recheck();await model.recheck();
    });}finally{proof.provenance.fill(0);}
   }finally{selection.value?.provenance.fill(0);component.fill(0);}
  });
 }};
}
