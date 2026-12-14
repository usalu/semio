import {randomBytes} from "node:crypto";
import {lstatSync,mkdirSync,mkdtempSync,readdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES} from "@semio-tech/framework-os/modules/directory/schema/document-open";
import {withLocalHubHostTaskV1,TRUSTED_CATALOG_READINESS_STALL_BOUND_MS,type LocalHubHostV1} from "../../../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {createTrustedCatalogProvenanceDirectoryV1,trustedCatalogByteClaimV1} from "../../../../🟦️.ts";
import {trustedBootstrapFileObservationControlV1,trustedBootstrapFsyncDirectory,type TrustedBootstrapPublishedV1} from "../../../../🗃️bootstrap-bundle/🟦️.ts";
import type {TrustedBootstrapPackageSpecV1} from "../../../../🧭️bootstrap-selection/🟦️.ts";
import {trustedBootstrapReadCurrentPointer} from "../../../🔄️rotation-and-current-pointer/🟦️.ts";
import {runTrustedPublicationChild,trustedPublicationChildReceipt,type TrustedPublicationChildResultV1} from "../../../📮️receipts-and-publication-child/🟦️.ts";
import {carryMeasuredFileV1,withRetainedMixedCatalogCandidateV1} from "../📦️staging/🟦️.ts";

type FileObservation=Parameters<typeof trustedCatalogByteClaimV1>[2];

async function carryGenerationV1(source:string,target:string,control:FileObservation,path=""):Promise<void>{
 const parent=join(source,path);
 for(const name of readdirSync(parent)){
  const child=join(path,name),info=lstatSync(join(source,child));
  if(info.isSymbolicLink())throw Error("Mixed release generation encountered a link");
  if(info.isDirectory()){
   createTrustedCatalogProvenanceDirectoryV1(target,join(target,child));
   await carryGenerationV1(source,target,control,child);
  }else if(info.isFile())await carryMeasuredFileV1(source,target,child,control);
  else throw Error("Mixed release generation requires regular files");
 }
 trustedBootstrapFsyncDirectory(join(target,path));
}

/** 📮️ Publishes a first mixed generation in the caller's isolated native Hub owner. */
export function withPublishedRetainedMixedCatalogV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,selection:readonly TrustedBootstrapPackageSpecV1[],groupIds:readonly string[],consume:(published:TrustedBootstrapPublishedV1,actual:CompilerAdmissionControl)=>Promise<T>):Promise<T>{
 if(typeof consume!=="function")throw Error("Actual mixed release consumer required");
 return withLocalHubHostTaskV1(host,control,context=>{
  const {dataRoot,binaryPath,environment}=context;
  if(trustedBootstrapReadCurrentPointer(dataRoot))throw Error("Mixed release publication requires a fresh isolated Hub owner");
  return withRetainedMixedCatalogCandidateV1(host,control,selection,groupIds,async(candidate,actual)=>{
   const remainingMs=()=>{const remaining=checkResourceLeaseControl(actual);if(remaining===null)throw Error("Finite mixed publication phase required");return remaining;};
   const observation=trustedBootstrapFileObservationControlV1({cancelled:()=>actual.signal.aborted,remainingMs,checkpoint:()=>{remainingMs();}},DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES);
   const generations=join(dataRoot,"trusted-catalog","generations");
   createTrustedCatalogProvenanceDirectoryV1(dataRoot,generations);
   const generation=join(generations,candidate.generationId);
   const evidence=mkdtempSync(join(context.diagnosticsRoot,"mixed-"));
   mkdirSync(generation,{mode:0o700});
   let transportStarted=false;
   try{
    await carryGenerationV1(candidate.root,generation,observation);
    const staged=await trustedCatalogByteClaimV1(generation,join(generation,"trusted-catalog.json"),observation);
    if(staged.sha256!==candidate.bundleSha256)throw Error("Mixed release publication copy differs from its private candidate");
    trustedBootstrapFsyncDirectory(generations);
    const command={schema:"semio.hub.trusted-catalog-publication/v1",requestId:randomBytes(16).toString("hex"),profileId:candidate.profileId,generationId:candidate.generationId,bundleSha256:candidate.bundleSha256,expectedCurrentSha256:null,sourceCutDigest:candidate.sourceCutDigest};
    const input=Buffer.from(JSON.stringify(command)+"\n");
    let lastProgress=performance.now(),result:TrustedPublicationChildResultV1|undefined;
    try{
     transportStarted=true;
     result=await runTrustedPublicationChild(binaryPath,["trusted-catalog","publish"],input,dataRoot,evidence,{cancelled:()=>actual.signal.aborted,remainingMs:()=>Math.min(remainingMs(),TRUSTED_CATALOG_READINESS_STALL_BOUND_MS-(performance.now()-lastProgress)),progressed:()=>{remainingMs();lastProgress=performance.now();}},environment);
     const published=trustedPublicationChildReceipt(result,command,"1",evidence),current=trustedBootstrapReadCurrentPointer(dataRoot);
     if(!current||current.sha256!==published.currentSha256||current.pointer.sourceCutDigest!==candidate.sourceCutDigest)throw Error("Mixed release current pointer differs from the native publication receipt");
     return consume(Object.freeze({...current.pointer,bundlePath:join(generation,"trusted-catalog.json"),currentSha256:current.sha256}),actual);
    }finally{result?.bytes.fill(0);input.fill(0);}
   }finally{
    if(!transportStarted)rmSync(generation,{recursive:true,force:true});
   }
  });
 });
}
