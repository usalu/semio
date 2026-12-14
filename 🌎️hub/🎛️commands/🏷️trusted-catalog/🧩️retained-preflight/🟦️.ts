import {createHash} from "node:crypto";
import {isAbsolute,join,relative,sep} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES} from "@semio-tech/framework/directory/schema";
import {SHIPPED_COMPONENT_MAX_BYTES} from "@semio-tech/framework-plugin/describe/component-receipt";
import {browserActorImportAdmissionV1} from "@semio-tech/framework-plugin/browser-bundle/script";
import {withExistingCheckoutSnapshotV1,readCheckoutSnapshotRowsV1} from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {withPreparedRetainedComponentClaimV1} from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🟦️.ts";
import {withComponentModelV1} from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts";
import {componentStageTargetsV1} from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import {DESCRIPTOR_PACK_FILENAME} from "@semio-tech/framework-plugin/describe/component-build";
import {readArtifactBytesV1} from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {trustedBootstrapCommittedClaimsV1,trustedBootstrapPreflightDescriptorsV1,trustedBootstrapPreflightSelectionV1,trustedBootstrapReadRegular,type TrustedBootstrapPackageSpecV1} from "../../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";

/** 🧊️ Checks selected canonical release models while the exact snapshot, prepared claim and model tasks are held. */
export async function withRetainedPreflightModelsV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,selection:readonly TrustedBootstrapPackageSpecV1[],snapshotRoot:string):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 if(!isAbsolute(snapshotRoot)||!selection.length||new Set(selection.map(row=>row.pluginId)).size!==selection.length)throw Error("Exact managed snapshot and selected packages required");
 await withExistingCheckoutSnapshotV1(workspace,snapshotRoot,control.signal,async snapshot=>{
  const check=()=>checkResourceLeaseControl(control);check();
  const rows=await readCheckoutSnapshotRowsV1(snapshot.root),claims=trustedBootstrapCommittedClaimsV1(snapshot.root,selection),targets=componentStageTargetsV1(snapshot.root);
  const chosen=selection.map(spec=>{const found=targets.filter(target=>target.pluginId===spec.pluginId&&target.packageName===spec.cargoPackage&&target.packageId===spec.componentPackageId);const committed=claims.filter(row=>row.spec.pluginId===spec.pluginId);if(found.length!==1||committed.length!==1||committed[0]!.cratePath!==found[0]!.cratePath)throw Error("Exact selected retained component owner required");return {spec,target:found[0]!,claim:committed[0]!.claims};});
  const snapshotFile=(path:string,maximum:number)=>{check();const part=relative(snapshot.root,path);if(!part||isAbsolute(part)||part===".."||part.startsWith(".."+sep))throw Error("Snapshot file escaped selected source");const bytes=trustedBootstrapReadRegular(path,maximum,"retained preflight source",check),digest=rows.get(part.split(sep).join("/"));if(!digest||createHash("sha256").update(bytes).digest("hex")!==digest)throw Error("Retained preflight source differs from its snapshot");return bytes;};
  const verifySource=()=>{snapshotFile(join(snapshot.root,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json"),4194304);for(const {spec,target} of chosen){snapshotFile(target.manifestPath,1048576);snapshotFile(join(target.ownerRoot,"🔣️.json"),DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES);snapshotFile(join(target.ownerRoot,DESCRIPTOR_PACK_FILENAME),DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES);if(spec.linkedCodecRegistry)snapshotFile(join(snapshot.root,spec.linkedCodecRegistry),4194304);}};
  verifySource();
  trustedBootstrapPreflightSelectionV1(snapshot.root,selection);
  trustedBootstrapPreflightDescriptorsV1(snapshot.root,selection);
  verifySource();
  await withPreparedRetainedComponentClaimV1(workspace,invocation,{sourceRoot:snapshot.root,sourceDigest:snapshot.digest},new Set(selection.map(row=>row.pluginId)),async(claim,phase)=>{
   const held:Parameters<Parameters<typeof withComponentModelV1>[4]>[0][]=[];
   const next=async(index:number,actualControl:ResourceLeaseControl):Promise<void>=>{
    const item=chosen[index];
    if(!item){for(const model of held)await model.recheck();verifySource();return;}
    await withComponentModelV1(workspace,invocation,{version:1,mode:"release",pluginId:item.spec.pluginId,cratePath:item.target.cratePath},actualControl,async model=>{
     if(model.receipt.packageId!==item.spec.componentPackageId||model.pair.version!==item.claim.identity.version)throw Error("Retained model differs from selected package identity");
     const descriptor=await readArtifactBytesV1(model.descriptorPack,DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES,model.control.signal);let component:Uint8Array|undefined;
     try{component=await readArtifactBytesV1(model.component,SHIPPED_COMPONENT_MAX_BYTES,model.control.signal);if(!Buffer.from(descriptor).equals(Buffer.from(snapshotFile(join(item.target.ownerRoot,DESCRIPTOR_PACK_FILENAME),DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES))))throw Error("Retained model differs from committed snapshot descriptor");const imports=browserActorImportAdmissionV1(component);if(imports.refused.length)throw Error("Retained model imports a refused browser actor interface");await model.recheck();held.push(model);try{await next(index+1,model.control);}finally{held.pop();}await model.recheck();}
     finally{descriptor.fill(0);component?.fill(0);}
    },claim);
   };
   await next(0,phase);
  });
 });
}
