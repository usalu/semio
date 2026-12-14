import {createHash} from "node:crypto";
import {withRepositoryArtifactDestinationV1,stageRepositoryArtifacts} from "@semio-tech/repo-lib/artifacts";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {withNativeBuildCompilationTaskV1,type NativeBuildOutcomeV1} from "@semio-tech/process/native-release";
import {readCompletedCargoPublicationReferenceV1,type CompletedCargoPublicationReferenceV1} from "@semio-tech/process/artifacts/native-build/receipt/retention/reference";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {decodeCargoProvenanceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {readArtifactBytesV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {freshComponentCompilerManifestV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏭️fresh-component/🟦️.ts";
import {requireRetainedFactoryModelsViewV1,type RetainedFactoryModelsViewV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🏭️factory/🟦️.ts";
import {trustedCargoCompilationPlanV1} from "../../../../📦️cargo/🟦️.ts";

type Unit=ReturnType<typeof decodeCargoProvenanceV1>["units"][number];
type FileFact=Readonly<{sha256:string;byteLength:number}>;
/** 🎯️ Matches one model to its unique exact retained compiler output, if present in this pass. */
export function matchRetainedFactoryCompilerOutputV1(units:readonly Unit[],manifest:string,receipt:Readonly<{wasmSha256:string;wasmBytes:number}>,files:ReadonlyMap<string,FileFact>):Readonly<{path:string;sha256:string;byteLength:number}>|undefined{
 const matches=units.filter(unit=>unit.message.manifest_path===manifest).flatMap(unit=>unit.artifacts.filter(artifact=>artifact.sha256===receipt.wasmSha256));
 if(matches.length>1)throw Error("One actual factory compiler output required");const match=matches[0];if(!match)return undefined;const file=files.get("blobs/"+match.sha256);if(!file||file.sha256!==receipt.wasmSha256||file.byteLength!==receipt.wasmBytes)throw Error("Exact retained factory compiler bytes required");return Object.freeze({path:match.path,sha256:file.sha256,byteLength:file.byteLength});
}

/** 📦️ Publishes real completed compiler packets while the captured pass and every factory model are held. */
export async function publishRetainedFactoryCompilerEvidenceV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,outcome:NativeBuildOutcomeV1,view:RetainedFactoryModelsViewV1,maximumObservationBytes:number):Promise<ReadonlyMap<string,CompletedCargoPublicationReferenceV1>>{
 requireRetainedFactoryModelsViewV1(view,invocation,control);
 if(!Number.isSafeInteger(maximumObservationBytes)||maximumObservationBytes<1||outcome.failed.length||outcome.observations.length!==1||outcome.compilations.length!==1||outcome.observations[0]!.pass!==outcome.compilations[0]!.pass||!view.members.length)throw Error("One bounded completed factory Cargo pass required");
 const observed=outcome.observations[0]!,capture=outcome.compilations[0]!,bytes=await readArtifactBytesV1(observed.path,maximumObservationBytes,control.signal),sha=createHash("sha256").update(bytes).digest("hex"),text=new TextDecoder("utf-8",{fatal:true}).decode(bytes),references=new Map<string,CompletedCargoPublicationReferenceV1>();
 try{return await withNativeBuildCompilationTaskV1(capture.capture,async compilation=>{
  if(compilation.observationSha256!==sha||compilation.observation!==text)throw Error("Exact unchanged completed factory compiler observation required");const record=decodeCargoProvenanceV1(text);if(record.status!==0||record.cancelled)throw Error("Actual successful factory compiler observation required");const index=compilation.files.get("index.json"),receipt=compilation.files.get("receipt.json");if(!index||!receipt||receipt.sha256!==sha)throw Error("Complete original factory compiler packet required");
  for(const {shard,model} of view.members){const manifest=await freshComponentCompilerManifestV1(workspace,model.intent.cratePath,"release",compilation.origin,record,view.source),originalArtifact=matchRetainedFactoryCompilerOutputV1(record.units,manifest,model.receipt,compilation.files);if(!originalArtifact||references.has(shard.component))throw Error("Every distinct factory must bind exactly one compiler output");
   const reference=readCompletedCargoPublicationReferenceV1({version:1,mode:compilation.origin.mode,kind:"component",pass:observed.pass,receiptSha256:receipt.sha256,indexSha256:index.sha256,originalArtifact});requireRetainedFactoryModelsViewV1(view,invocation,control);await view.recheck();await compilation.recheck();
   await withRepositoryCacheStoreV1(workspace,"products",invocation,compilation.control,(store,phase)=>{const plan=trustedCargoCompilationPlanV1(store.root,reference);return withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,directory:plan.path},destination=>stageRepositoryArtifacts(destination,plan.owner,new Map([...compilation.files].map(([name,file])=>[name,file.path]))));});
   await compilation.recheck();await view.recheck();requireRetainedFactoryModelsViewV1(view,invocation,control);references.set(shard.component,reference);
  }
  if(references.size!==view.roster.shards.length)throw Error("Complete retained factory compiler roster required");return references;
 });}finally{bytes.fill(0);}
}
