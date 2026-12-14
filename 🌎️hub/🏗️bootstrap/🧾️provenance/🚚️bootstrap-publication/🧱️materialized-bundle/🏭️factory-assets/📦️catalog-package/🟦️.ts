import {createHash} from "node:crypto";
import {isDeepStrictEqual} from "node:util";
import {join} from "node:path";
import {decodePackValue,packValueToExactJson} from "@semio-tech/framework-os";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES} from "@semio-tech/framework/directory/schema";
import {buildTrustedBundleGroupedPackageV1,type TrustedBundleGroupedPackageV1} from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🟦️.ts";
import type {LocalHubHostV1} from "../../../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {trustedBootstrapDescriptorClaims,trustedBootstrapResolveDependencies,type TrustedBootstrapIdentityV1,type TrustedBootstrapCodec} from "../../../../🧮️bootstrap-claims/🟦️.ts";
import {trustedBootstrapComponentCodecRowsV1,trustedBootstrapDescriptorKindsV1,trustedBootstrapHostedKindsV1,trustedBootstrapReadRegular} from "../../../../🧭️bootstrap-selection/🟦️.ts";
import {trustedBootstrapFsyncDirectory,trustedBootstrapHubOpenTargetsV1,trustedBootstrapWriteNew} from "../../../../🗃️bootstrap-bundle/🟦️.ts";
import type {GroupedPluginModuleV1} from "../../../../🗃️bootstrap-bundle/🧩️grouped-module/🟦️.ts";
import {canonicalPhaseJsonV1} from "../../../../♻️phase-receipts/🟦️.ts";
import {withRetainedGroupedModuleStagingV1} from "../../../../🗃️bootstrap-bundle/🧩️grouped-module/📤️staging/🟦️.ts";
import {createTrustedCatalogProvenanceDirectoryV1} from "../../../../🟦️.ts";
import {withTrustedFactoryAssetsV1,type TrustedFactoryAssetsV1,type TrustedFactoryAssetIssuerV1} from "../🟦️.ts";

type GroupedSelectionV1=Readonly<{pluginId:string;packageId:string;closure:readonly TrustedBootstrapIdentityV1[];dependencyCodecs:Readonly<Record<string,readonly TrustedBootstrapCodec[]>>}>;
type GroupedStageV1=Readonly<{assets:string;observations:string;work:string}>;

async function factoryCatalogFactsV1(host:LocalHubHostV1,selection:GroupedSelectionV1,stage:GroupedStageV1,assets:TrustedFactoryAssetsV1,issuer:TrustedFactoryAssetIssuerV1){
 const {context,production,view}=issuer,tool=production.emitter,checked=()=>{checkResourceLeaseControl(tool.control);};
 const source=assets.transport.descriptor,bytes=trustedBootstrapReadRegular(join(stage.assets,source.path),DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES,"grouped release descriptor",checked);
 try{
  if(bytes.byteLength!==source.byteLength||createHash("sha256").update(bytes).digest("hex")!==source.sha256)throw Error("Grouped release descriptor changed after staging");
  const claims=trustedBootstrapDescriptorClaims(bytes),descriptor=packValueToExactJson(decodePackValue(bytes)) as Record<string,any>;
  if(claims.identity.pluginId!==selection.pluginId||claims.identity.packageId!==selection.packageId||(descriptor.role!=="plugin"&&descriptor.role!=="extension"))throw Error("Grouped release descriptor differs from the selected identity");
  const manifestKinds=trustedBootstrapDescriptorKindsV1(descriptor).map(kind=>[String(kind.id),String(kind.schema)] as const);
  const hosted=trustedBootstrapHostedKindsV1(selection.pluginId,descriptor,selection.dependencyCodecs),factory=assets.transport.factories.find(member=>member.component===assets.transport.codecOwner);
  if(!factory)throw Error("Exact source-authored release codec owner required");
  const observed=manifestKinds.length
   ?await trustedBootstrapComponentCodecRowsV1(context.invocation,tool.control,view.source.sourceRoot,tool.path,join(stage.assets,factory.componentFile.path),join(stage.work,"factory-codecs.json"),manifestKinds)
   :{rows:[],unowned:hosted.unowned};
  const targets=await trustedBootstrapHubOpenTargetsV1(host,tool.control,selection.pluginId,bytes,[...observed.rows,...hosted.rows],observed.unowned,hosted.unbound);
  const openTargets=targets.map(({pluginId,...target})=>{
   if(pluginId!==selection.pluginId)throw Error("Grouped release open target belongs to another package");
   return target;
  });
  await tool.recheck();
  return { ...claims.identity,role:descriptor.role as "plugin"|"extension",dependencies:trustedBootstrapResolveDependencies(claims,selection.closure),executionProtocol:claims.executionProtocol,nativeCodecs:observed.rows,openTargets,...(assets.creationTarget?{creationTarget:assets.creationTarget}:{}) };
 }finally{bytes.fill(0);}
}

/** 📦️ Stages one real grouped release package under the retained Hub without selecting a catalog generation. */
export function withMaterializedTrustedFactoryGroupPackageV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,selection:GroupedSelectionV1,stage:GroupedStageV1,consume:(record:TrustedBundleGroupedPackageV1,assets:TrustedFactoryAssetsV1)=>Promise<T>):Promise<T>{
 const selected=structuredClone(selection),directories=Object.freeze({...stage});
 if(typeof consume!=="function")throw Error("Actual grouped release package consumer required");
 return withTrustedFactoryAssetsV1(host,control,selected.pluginId,directories.assets,directories.observations,async(assets,issuer)=>{
  const checked=()=>{checkResourceLeaseControl(issuer.view.control);};
  const blobs=join(directories.assets,"plugin-modules"),common=await factoryCatalogFactsV1(host,selected,directories,assets,issuer);
  createTrustedCatalogProvenanceDirectoryV1(directories.assets,blobs);
  return withRetainedGroupedModuleStagingV1(host,issuer.view.control,issuer.view,blobs,async module=>{
   const path="packages/"+selected.pluginId+"/plugin-module.json",record={path,byteLength:module.byteLength,sha256:module.sha256,blake3:module.blake3};
   const manifest=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(module.manifest)) as GroupedPluginModuleV1;
   const group=assets.transport;
   if(manifest.pluginId!==group.pluginId||manifest.packageId!==group.packageId||manifest.version!==common.version||manifest.sourceCutDigest!==group.sourceCutDigest||manifest.descriptorSha256!==group.descriptor.sha256||manifest.factories.length!==group.factories.length)throw Error("Grouped browser manifest differs from the held package");
   for(const [index,member] of manifest.factories.entries()){
    const raw=group.factories[index]!;
    if(member.component!==raw.component||member.package!==raw.package||member.componentSha256!==raw.componentFile.sha256||!isDeepStrictEqual(member.apps,raw.apps))throw Error("Grouped browser manifest names a different factory");
   }
   const portableRoster={...assets.roster,members:assets.roster.members.map(row=>{
    const {originalArtifact,...compiler}=row.compiler;
    if(!originalArtifact)throw Error("Actual retained factory compiler output required");
    return {...row,compiler:{...compiler,originalArtifact:{byteLength:originalArtifact.byteLength,sha256:originalArtifact.sha256}}};
   })};
   const witness={version:1,groupOwnerSha256:assets.ownerSha256,groupEvidenceSha256:assets.evidenceSha256,roster:portableRoster,transport:group,module:{defaultComponent:manifest.defaultComponent,factories:manifest.factories,files:manifest.files},moduleRecord:record,...(common.creationTarget?{creationTarget:common.creationTarget}:{})};
   const bytes=new TextEncoder().encode(canonicalPhaseJsonV1(witness)+"\n"),releaseWitness={path:"packages/"+selected.pluginId+"/release-witness.json",byteLength:bytes.byteLength,sha256:createHash("sha256").update(bytes).digest("hex")};
   const seal=buildTrustedBundleGroupedPackageV1(common,group,record,releaseWitness);
   trustedBootstrapWriteNew(join(directories.assets,releaseWitness.path),bytes,checked);
   trustedBootstrapWriteNew(join(directories.assets,path),module.manifest,checked);
   trustedBootstrapFsyncDirectory(join(directories.assets,"packages",selected.pluginId));
   return consume(seal,assets);
  });
 },{facet:"browser"});
}
