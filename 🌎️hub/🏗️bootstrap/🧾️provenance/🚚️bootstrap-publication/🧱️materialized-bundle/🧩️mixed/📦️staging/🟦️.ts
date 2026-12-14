import {createHash} from "node:crypto";
import {closeSync,fsyncSync,lstatSync,mkdirSync,mkdtempSync,openSync,readdirSync,realpathSync,rmSync,writeSync} from "node:fs";
import {dirname,join} from "node:path";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES} from "@semio-tech/framework-os/modules/directory/schema/document-open";
import {withLocalHubHostTaskV1,withRetainedLocalHubSourceV1,type LocalHubHostV1} from "../../../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1} from "../../../../🟦️.ts";
import {trustedBootstrapFileObservationControlV1,trustedBootstrapFsyncDirectory,trustedBootstrapGenerationReceipt,trustedBootstrapVerifyGeneration,trustedBootstrapWriteNew,type TrustedBootstrapMaterializationV1} from "../../../../🗃️bootstrap-bundle/🟦️.ts";
import {trustedBootstrapCommittedClaimsV1,trustedBootstrapProfileIdV1,trustedBootstrapReadRegular,type TrustedBootstrapPackageSpecV1} from "../../../../🧭️bootstrap-selection/🟦️.ts";
import {trustedBootstrapResolveClosure,type TrustedBootstrapCodec} from "../../../../🧮️bootstrap-claims/🟦️.ts";
import {canonicalPhaseJsonV1} from "../../../../♻️phase-receipts/🟦️.ts";
import {withRetainedMaterializedTrustedCatalogProductionV1} from "../../🟦️.ts";
import {withMaterializedTrustedFactoryGroupPackageV1} from "../../🏭️factory-assets/📦️catalog-package/🟦️.ts";
import type {TrustedBundleGroupedPackageV1} from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🟦️.ts";
import {assembleTrustedMixedBundleV1} from "../🟦️.ts";

type SingletonRowV1=Parameters<typeof assembleTrustedMixedBundleV1>[1][number]&Readonly<{nativeCodecs:readonly TrustedBootstrapCodec[]}>;
type SingletonBundleV1=Readonly<{packages:readonly SingletonRowV1[]}>;
type MixedCandidateV1=Readonly<{root:string;bundlePath:string;bundleSha256:string;profileId:string;generationId:string;sourceCutDigest:string;singletonProduction:TrustedBootstrapMaterializationV1;factoryObservationRoot:string}>;
type Observation=Parameters<typeof trustedCatalogByteClaimV1>[2];

/** 📋️ Copies a single scoped file from its observed byte stream and remeasures the private destination. */
export async function carryMeasuredFileV1(from:string,to:string,path:string,control:Observation):Promise<void>{
 const output=join(to,path),file=openSync(output,"wx",0o600);
 try{
  const source=await trustedCatalogByteClaimV1(from,join(from,path),control,chunk=>{
   for(let offset=0;offset<chunk.byteLength;){
    const count=writeSync(file,chunk,offset,chunk.byteLength-offset);
    if(count<=0)throw Error("Mixed catalog staging write made no progress");
    offset+=count;
   }
  });
  fsyncSync(file);
  const target=await trustedCatalogByteClaimV1(to,output,control);
  if(target.relativePath!==source.relativePath||target.sha256!==source.sha256||target.byteLength!==source.byteLength)throw Error("Mixed catalog copy lost its measured source");
 }finally{closeSync(file);}
}

async function carrySingletonGenerationV1(receipt:TrustedBootstrapMaterializationV1,stage:string,control:Observation,check:()=>void):Promise<readonly SingletonRowV1[]>{
 const bytes=trustedBootstrapReadRegular(receipt.bundlePath,4*1024*1024,"retained singleton source bundle",check);
 if(createHash("sha256").update(bytes).digest("hex")!==receipt.bundleSha256)throw Error("Exact retained singleton bundle required");
 const source=dirname(receipt.bundlePath),parsed=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)) as SingletonBundleV1;
 const verify=()=>trustedBootstrapVerifyGeneration(source,bytes,new Map(parsed.packages.map(row=>[row.pluginId,trustedBootstrapGenerationReceipt(row)])),check);
 verify();
 for(const path of ["packages","plugin-modules"])createTrustedCatalogProvenanceDirectoryV1(stage,join(stage,path));
 for(const row of parsed.packages){
  const path="packages/"+row.pluginId;
  createTrustedCatalogProvenanceDirectoryV1(stage,join(stage,path));
  for(const name of readdirSync(join(source,path)))await carryMeasuredFileV1(source,stage,path+"/"+name,control);
  trustedBootstrapFsyncDirectory(join(stage,path));
 }
 for(const name of readdirSync(join(source,"plugin-modules")))await carryMeasuredFileV1(source,stage,"plugin-modules/"+name,control);
 verify();
 return parsed.packages;
}

/** 🪺️ Lends a private mixed release generation while its source and actual producer owners remain held. */
export function withRetainedMixedCatalogCandidateV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,selection:readonly TrustedBootstrapPackageSpecV1[],groupIds:readonly string[],consume:(candidate:MixedCandidateV1,control:CompilerAdmissionControl)=>Promise<T>):Promise<T>{
 const selected=selection.map(row=>Object.freeze({...row})),groups=new Set(groupIds);
 const singleton=selected.filter(row=>!groups.has(row.pluginId)),grouped=selected.filter(row=>groups.has(row.pluginId));
 if(typeof consume!=="function"||groups.size===0||groups.size!==grouped.length||grouped.length!==groupIds.length||!singleton.some(row=>row.pluginId==="stdio")||new Set(selected.map(row=>row.pluginId)).size!==selected.length)throw Error("Exact mixed release selection required");
 return withRetainedLocalHubSourceV1(host,control,source=>withLocalHubHostTaskV1(host,control,async context=>{
  const id=trustedBootstrapProfileIdV1(selected),claims=trustedBootstrapCommittedClaimsV1(source.root,selected);
  const identities=claims.map(({spec,claims})=>{
   const identity=claims.identity;
   if(identity.pluginId!==spec.pluginId||identity.packageId!==spec.componentPackageId)throw Error("Exact committed mixed package identity required");
   return identity;
  });
  const dependencies=trustedBootstrapResolveClosure(id,new Map(claims.map(({spec,claims})=>[spec.pluginId,claims])),identities);
  for(const spec of singleton)if(dependencies.get(spec.pluginId)?.some(row=>groups.has(row.pluginId)))throw Error("Singleton production must form a closed dependency prefix of the mixed release");
  const ready=new Set(singleton.map(row=>row.pluginId)),ordered:typeof grouped=[];
  while(ordered.length<grouped.length){
   const next=grouped.find(spec=>!ready.has(spec.pluginId)&&dependencies.get(spec.pluginId)?.every(row=>ready.has(row.pluginId)));
   if(!next)throw Error("Grouped dependency production cannot be ordered");
   ready.add(next.pluginId);
   ordered.push(next);
  }
  const owned=join(realpathSync(context.dataRoot),"trusted-catalog");
  createTrustedCatalogProvenanceDirectoryV1(realpathSync(context.dataRoot),owned);
  const temporary=mkdtempSync(join(owned,"mixed-")),root=join(temporary,"bundle"),observations=join(temporary,"observations"),work=join(temporary,"work");
  try{
   for(const path of [root,observations,work])mkdirSync(path,{mode:0o700});
   return await withRetainedMaterializedTrustedCatalogProductionV1(host,control,singleton,async(receipt,phase,actualSource)=>{
    if(actualSource!==source.root)throw Error("Mixed package owners use different source roots");
    const remainingMs=()=>{const remaining=checkResourceLeaseControl(phase);if(remaining===null)throw Error("Finite mixed catalog phase required");return remaining;};
    const check=()=>{remainingMs();};
    const observation=trustedBootstrapFileObservationControlV1({cancelled:()=>phase.signal.aborted,remainingMs,checkpoint:check},DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES);
    const rows=await carrySingletonGenerationV1(receipt,root,observation,check);
    for(const row of rows)if(!identities.some(identity=>identity.pluginId===row.pluginId&&identity.packageId===row.packageId&&identity.version===row.version))throw Error("Retained singleton differs from the committed mixed closure");
    const dependencyCodecs=Object.fromEntries(rows.map(row=>[row.pluginId,row.nativeCodecs]));
    const retained:TrustedBundleGroupedPackageV1[]=[];
    const lend=async(index:number):Promise<T>=>{
     const spec=ordered[index];
     if(spec){
      const packageWork=join(work,spec.pluginId);
      mkdirSync(packageWork,{mode:0o700});
      return withMaterializedTrustedFactoryGroupPackageV1(host,phase,{pluginId:spec.pluginId,packageId:spec.componentPackageId,closure:identities,dependencyCodecs},{assets:root,observations,work:packageWork},async(row,assets)=>{
       if(assets.transport.sourceCutDigest!==source.digest||!identities.some(identity=>identity.pluginId===row.pluginId&&identity.packageId===row.packageId&&identity.version===row.version))throw Error("Grouped release differs from the selected mixed closure");
       retained.push(row);
       dependencyCodecs[row.pluginId]=row.nativeCodecs;
       return lend(index+1);
      });
     }
     const packages=[...rows,...retained],targets=packages.flatMap(({pluginId,packageId,version,openTargets})=>openTargets.map(target=>({package:{pluginId,packageId,version},target})));
     const bundle=assembleTrustedMixedBundleV1(id,packages,targets),{generationId,selectedClosure}=bundle.profiles[0]!;
     const indexRows=selectedClosure.flatMap(({pluginId,packageId})=>{
      const group=retained.find(row=>row.pluginId===pluginId);
      return group?[{pluginId,packageId,releaseWitness:group.releaseWitness}]:[];
     });
     const bundlePath=join(root,"trusted-catalog.json"),bytes=Buffer.from(canonicalPhaseJsonV1(bundle)+"\n");
     if(bytes.byteLength>4*1024*1024)throw Error("Mixed catalog bundle exceeds 4 MiB");
     trustedBootstrapWriteNew(bundlePath,bytes,check);
     trustedBootstrapWriteNew(join(root,"trusted-release-witness-index.json"),Buffer.from(canonicalPhaseJsonV1({version:1,generationId,sourceCutDigest:source.digest,groups:indexRows})+"\n"),check);
     for(const path of [join(root,"packages"),join(root,"plugin-modules"),root])trustedBootstrapFsyncDirectory(path);
     const readBack=await trustedCatalogByteClaimV1(root,bundlePath,observation);
     if(!lstatSync(root).isDirectory()||readBack.byteLength!==bytes.byteLength||readBack.sha256!==createHash("sha256").update(bytes).digest("hex"))throw Error("Mixed catalog bytes changed during staging");
     return consume(Object.freeze({root,bundlePath,bundleSha256:readBack.sha256,profileId:id,generationId,sourceCutDigest:source.digest,singletonProduction:receipt,factoryObservationRoot:observations}),phase);
    };
    return lend(0);
   });
  }finally{rmSync(temporary,{recursive:true,force:true});}
 }));
}
