import {basename,dirname,isAbsolute,join,relative,sep} from "node:path";
import {existsSync,mkdirSync,realpathSync,rmSync} from "node:fs";
import {blake3Hex} from "@semio-tech/framework-hash";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {observePhysicalFileV1,readPhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import type {LocalHubHostV1,LocalHubHostContextV1} from "../../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {trustedBootstrapBrowserActorV1} from "../../../🧮️bootstrap-claims/🟦️.ts";
import {trustedBootstrapFsyncDirectory,trustedBootstrapWriteNew,trustedBootstrapFileObservationControlV1} from "../../../🗃️bootstrap-bundle/🟦️.ts";
import {createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1,type ActorProducerV1} from "../../../🟦️.ts";
import {canonicalPhaseJsonV1} from "../../../♻️phase-receipts/🟦️.ts";
import {withRetainedHubClosedBrowserActorV1} from "../../📸️retained-actor/🟦️.ts";
import {withRetainedHubProducedFactoryModelsV1,type RetainedHubFactoryProductionV1} from "../../📸️retained-component/🏭️factory/🟦️.ts";
import type {RetainedFactoryModelsViewV1} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🏭️factory/🟦️.ts";
import {observeTrustedReleaseGroupTransportV1,type TrustedReleaseGroupTransportV1} from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🟦️.ts";
import {trustedReleaseGroupOwnerDigestV1} from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";
import type {TrustedReleaseFactoryRosterV1,TrustedReleaseFactoryMemberV1} from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️factory-roster/🟦️.ts";
import {readTrustedFactorySourceV1} from "./🧬️source/🟦️.ts";

export type TrustedFactoryAssetsV1=Readonly<{transport:TrustedReleaseGroupTransportV1;ownerSha256:string;evidenceSha256:string;roster:TrustedReleaseFactoryRosterV1;creationTarget?:Readonly<{appId:string;artifactKind:string;artifactSchema:string}>;actorProducers:readonly Readonly<{path:string;byteLength:number;sha256:string}>[]}>;

export type TrustedFactoryAssetIssuerV1=Readonly<{view:RetainedFactoryModelsViewV1;context:LocalHubHostContextV1;production:RetainedHubFactoryProductionV1}>;

function checkPrivateFactoryStageV1(dataRoot:string,path:string):void{
 const root=realpathSync(dataRoot),physical=realpathSync(path),distance=relative(root,physical);
 if(path!==physical||!distance||isAbsolute(distance)||distance===".."||distance.startsWith(".."+sep))throw Error("Private canonical generation stage required");
}

/** 📂️ Materializes all trusted release factory assets while the real model and compiler owners are live. */
export function withTrustedFactoryAssetsV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,pluginId:string,stageRoot:string,observationRoot:string,consume:(assets:TrustedFactoryAssetsV1,issuer:TrustedFactoryAssetIssuerV1)=>Promise<T>,options:Readonly<{facet?:"model"|"browser"}>={}):Promise<T>{
 if(!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(pluginId)||typeof consume!=="function")throw Error("Exact private factory asset consumer required");
 return withRetainedHubProducedFactoryModelsV1(host,control,pluginId,async(view,references,context,production)=>{
  checkPrivateFactoryStageV1(context.dataRoot,stageRoot);checkPrivateFactoryStageV1(context.dataRoot,observationRoot);
  if(stageRoot===observationRoot)throw Error("Distinct asset and producer evidence stages required");
  const phase=view.control,remainingMs=()=>{
   const remaining=checkResourceLeaseControl(phase);if(remaining===null)throw Error("Finite trusted factory staging control required");return remaining;
  },check=()=>{remainingMs();};
  const observation=trustedBootstrapFileObservationControlV1({cancelled:()=>phase.signal.aborted,remainingMs,checkpoint:check});
  const base="packages/"+pluginId,packageStage=join(stageRoot,base),packageEvidence=join(observationRoot,base);
  createTrustedCatalogProvenanceDirectoryV1(stageRoot,dirname(packageStage));createTrustedCatalogProvenanceDirectoryV1(observationRoot,dirname(packageEvidence));
  mkdirSync(packageStage,{mode:0o700});
  let complete=false,evidenceCreated=false;
  try{
   mkdirSync(packageEvidence,{mode:0o700});evidenceCreated=true;
   const source=await readTrustedFactorySourceV1(view,observation),descriptor={path:base+"/descriptor.semio",byteLength:source.descriptor.claim.byteLength,sha256:source.descriptor.claim.sha256};
   try{trustedBootstrapWriteNew(join(stageRoot,descriptor.path),source.descriptor.bytes,check);}finally{source.descriptor.bytes.fill(0);}
   const members:TrustedReleaseFactoryMemberV1[]=[],actorProducers:{path:string;byteLength:number;sha256:string}[]=[];
   for(const [index,{shard,model}] of view.members.entries()){
    const compiler=references.get(shard.component);
    if(!compiler||compiler.originalArtifact?.sha256!==model.receipt.wasmSha256)throw Error("Exact retained factory compiler reference required");
    const slot=String(index).padStart(2,"0"),directory=base+"/f/"+slot,componentPath=directory+"/c.wasm",descriptorPath=directory+"/d.semio",actorPath=directory+"/a.mjs";
    if([componentPath,descriptorPath,actorPath].some(path=>join(stageRoot,path).length>256)||join(packageEvidence,slot+".json").length>256)throw Error("Bounded trusted factory stage path required");
    createTrustedCatalogProvenanceDirectoryV1(stageRoot,join(stageRoot,directory));
    const component=await readPhysicalFileV1(model.component,{...observation,maxBytes:67108864});
    try{
     if(component.claim.sha256!==model.receipt.wasmSha256||component.claim.byteLength!==model.receipt.wasmBytes)throw Error("Release factory component changed");
     const packed=await readPhysicalFileV1(model.descriptorPack,{...observation,maxBytes:4194304});
     try{
      if(packed.claim.sha256!==model.receipt.semanticDescriptorSha256)throw Error("Release factory descriptor changed");
      trustedBootstrapWriteNew(join(stageRoot,descriptorPath),packed.bytes,check);
     }finally{packed.bytes.fill(0);}
     trustedBootstrapWriteNew(join(stageRoot,componentPath),component.bytes,check);
     const componentFile={path:componentPath,byteLength:component.claim.byteLength,sha256:component.claim.sha256,blake3:blake3Hex(component.bytes)};
     await withRetainedHubClosedBrowserActorV1(host,phase,component.bytes,async produced=>{
      const actor=trustedBootstrapBrowserActorV1({kind:"closed-browser-actor",schema:produced.schema,codegenPolicy:produced.codegenPolicy,path:actorPath,byteLength:produced.byteLength,sha256:produced.sha256,sourceComponentSha256:produced.componentSha256,sourceDescriptorByteSha256:packed.claim.sha256,policySha256:produced.policySha256,importInterfaces:produced.importInterfaces},{componentSha256:component.claim.sha256,descriptorByteSha256:packed.claim.sha256},"wasm");
      if(actor.kind!=="closed-browser-actor")throw Error("Actual closed release factory actor required");
      trustedBootstrapWriteNew(join(stageRoot,actorPath),produced.bytes,check);
      const compilerDirectory=join(observationRoot,"compilers"),compilerPath=join(compilerDirectory,produced.producer.compiler.sha256+".mjs");
      createTrustedCatalogProvenanceDirectoryV1(observationRoot,compilerDirectory);
      if(!existsSync(compilerPath))trustedBootstrapWriteNew(compilerPath,produced.producer.compiler.bytes,check);
      const observedCompiler=await observePhysicalFileV1(compilerPath,observation);
      if(observedCompiler.sha256!==produced.producer.compiler.sha256||observedCompiler.byteLength!==produced.producer.compiler.byteLength)throw Error("Release factory actor compiler changed");
      const producer:ActorProducerV1={schema:"semio.os.closed-browser-actor-producer/v1",actor:await trustedCatalogByteClaimV1(stageRoot,join(stageRoot,actorPath),observation),component:await trustedCatalogByteClaimV1(stageRoot,join(stageRoot,componentPath),observation),descriptor:await trustedCatalogByteClaimV1(stageRoot,join(stageRoot,descriptorPath),observation),policyCanonical:produced.policyCanonical,policySha256:produced.policySha256,runtime:produced.producer.runtime,compiler:observedCompiler,inputs:produced.producer.inputs};
      const evidencePath=join(packageEvidence,slot+".json");
      trustedBootstrapWriteNew(evidencePath,new TextEncoder().encode(canonicalPhaseJsonV1(producer)+"\n"),check);
      const evidence=await observePhysicalFileV1(evidencePath,observation);actorProducers.push(evidence);
      members.push({component:shard.component,package:shard.package,cratePath:model.intent.cratePath,apps:shard.apps,sourceCutDigest:view.source.sourceDigest,modelGeneration:basename(model.root),componentFile,descriptorFile:{path:descriptorPath,byteLength:packed.claim.byteLength,sha256:packed.claim.sha256},receipt:model.receipt,compiler,actor,actorProducerSha256:evidence.sha256});
      trustedBootstrapFsyncDirectory(join(stageRoot,directory));
     });
    }finally{component.bytes.fill(0);}
   }
   trustedBootstrapFsyncDirectory(join(packageStage,"f"));trustedBootstrapFsyncDirectory(packageStage);trustedBootstrapFsyncDirectory(packageEvidence);
   await view.recheck();
   const roster:TrustedReleaseFactoryRosterV1={version:1,sourceCutDigest:view.source.sourceDigest,pluginId,packageId:source.packageId,descriptorSha256:descriptor.sha256,codecOwner:source.codecOwner,members};
   const expected={...roster,apps:view.roster.shards.flatMap(row=>row.apps)},transport=await observeTrustedReleaseGroupTransportV1(stageRoot,descriptor,roster,expected,observation);
   const result=await consume(Object.freeze({transport,ownerSha256:trustedReleaseGroupDurableOwnerDigestV1(transport),evidenceSha256:trustedReleaseGroupOwnerDigestV1(transport),roster:Object.freeze({...roster,members:Object.freeze(members.map(member=>Object.freeze(member)))}),...(source.creationTarget?{creationTarget:source.creationTarget}:{}),actorProducers:Object.freeze(actorProducers)}),Object.freeze({view,context,production}));
   await view.recheck();complete=true;return result;
  }finally{
   if(!complete){rmSync(packageStage,{recursive:true,force:true});if(evidenceCreated)rmSync(packageEvidence,{recursive:true,force:true});}
  }
 },options);
}
