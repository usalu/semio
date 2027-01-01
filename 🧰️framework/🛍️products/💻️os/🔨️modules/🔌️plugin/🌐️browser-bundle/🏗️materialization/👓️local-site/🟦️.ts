import {withFrozenLocalSiteHeldModelsV1,requirePinnedLocalSiteSelectionV1,type PinnedLocalSiteSourceV1} from "../../../📦️model/📸️local-site-proof/🧊️held.ts";
import {requireIssuedResourceControlDescendantV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {createHash,timingSafeEqual} from "node:crypto";
import {isAbsolute,join} from "node:path";
import {verifyRetainedFactoryTranspileV1} from "../👓️retained-factory/🟦️.ts";
import {finalizePluginDescriptor} from "../../🛂️descriptor/🟦️.ts";
import {verifySemanticDescriptorPairBytesV1} from "../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import type {StageFileV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
type Evidence=Readonly<{receipt:Uint8Array;sources:Uint8Array;descriptor:Uint8Array;pack:Uint8Array}>;
/** 🔐️ Requires the browser evidence to name the same held release model and exact transpiled cores. */
export function verifyOrdinaryBrowserBindingV1(model:Evidence&Readonly<{pluginId:string;rawComponentSha256:string;base:string}>,browser:Evidence&Readonly<{root:string}>,transpile:unknown,cores:readonly StageFileV1[]):readonly LocalSiteVerifiedCoreV1[]{
 if(!isAbsolute(browser.root))throw Error("Absolute browser artifact root required");
 for(const name of ["receipt","sources","pack"] as const)if(model[name].length!==browser[name].length||!timingSafeEqual(model[name],browser[name]))throw Error("Browser model evidence differs: "+name);
 const pair=verifySemanticDescriptorPairBytesV1(model.descriptor,model.pack);if(pair.pluginId!==model.pluginId)throw Error("Browser model identity differs");
 const expected=Buffer.from(finalizePluginDescriptor(model.pack,model.pluginId).json,"utf8");if(expected.length!==browser.descriptor.length||!timingSafeEqual(expected,browser.descriptor))throw Error("Browser model evidence differs: descriptor");
 verifyRetainedFactoryTranspileV1(transpile,{componentReceiptSha256:createHash("sha256").update(model.receipt).digest("hex"),rawComponentSha256:model.rawComponentSha256,base:model.base},cores);
 return Object.freeze(cores.map(core=>Object.freeze({pluginId:model.pluginId,file:core.path,path:join(browser.root,core.path),bytes:core.bytes,sha256:core.sha256})));
}

import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {artifactsStorageSchema,withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1,type RepositoryArtifactRequestV1} from "@semio-tech/repo-lib/artifacts";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {withComponentModelV1,type ComponentModelV1} from "../../../📦️model/👓️reading/🟦️.ts";
import {withLocalSiteSourceProofV1} from "../../../📦️model/📸️local-site-proof/🟦️.ts";
import {COMPONENT_RECEIPT_FILE,encodeComponentReceiptV1} from "../../../🖨️describe/🏷️component-receipt/🟦️.ts";
import {COMPONENT_SOURCES_FILE} from "../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {builtPluginModulesRootIn} from "../../../../🧑‍💻dev/♻️activation/🟦️.ts";
import {componentModuleOwnerV1,MODULE_SHARD_DIRECTORY,moduleDirectoryName} from "../../../📇️registry/📦️deployment/🟦️.ts";
import {registryModuleDirectories} from "../../../📇️registry/📖️catalog-view/🟦️.ts";
import type {DeployedRegistryEntryV1} from "../../../📇️registry/🔎️discovery/🧬️schema/🟦️.ts";
import {PREVIEW2_VENDOR_RELATIVE} from "../../🕸️imports/🟦️.ts";
import {readArtifactBytesV1} from "../../📦️distribution/📋️inventory/🟦️.ts";
import {verifyInspectedBrowserReceiptV1} from "../🧾️browser-receipt/🟦️.ts";
import {productionBrowserSources} from "../../../../🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts";
import {projectLocalSiteStartupV1, type LocalSiteStartupRowV1} from "./🚀️startup/🟦️.ts";

const maximumEvidenceBytes=16*1024*1024,decode=(bytes:Uint8Array)=>new TextDecoder("utf-8",{fatal:true}).decode(bytes);
type HeldBrowserGroupV1=Parameters<Parameters<typeof withRepositoryArtifactGroupTaskV1>[2]>[0];
export type LocalSiteSupportMemberV1=HeldBrowserGroupV1["artifacts"][number];
type LocalSiteVerifiedCoreV1=Readonly<{pluginId:string;file:string;path:string;bytes:number;sha256:string}>;
export type LocalSiteBrowserCoreV1=LocalSiteVerifiedCoreV1&Readonly<{directory:string;role:DeployedRegistryEntryV1["role"]}>;
export type LocalSiteSupportScopeV1<T>=(group:Parameters<Parameters<typeof withRepositoryArtifactGroupV1>[1]>[0],body:()=>Promise<T>)=>Promise<T>;
/** 🧷️ Narrows an already-held browser group to the exact two support requests; the caller retains authority for the group. */
export async function withLocalSiteSupportGroupV1<T>(held:HeldBrowserGroupV1,requests:readonly RepositoryArtifactRequestV1[],body:(members:readonly LocalSiteSupportMemberV1[],control:ResourceLeaseControl,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 const owners=new Set(["browser-support:preview2","browser-support:shard"]);if(requests.length!==2||new Set(requests.map(row=>row.path)).size!==2||new Set(requests.map(row=>row.owner)).size!==2||requests.some(row=>!owners.has(row.owner))||typeof body!=="function")throw Error("Exact browser support requests required");
 const members=requests.map(request=>{const found=held.artifacts.filter(row=>row.path===request.path);if(found.length!==1||found[0]!.owner!==request.owner)throw Error("Exact held browser support required");const row=found[0]!,names=new Set(row.files);if(!names.size||names.size!==row.files.length||names.has(".semio-artifact.json")||!row.fileDigests||!row.fileBytes)throw Error("Complete browser support observations required");names.add(".semio-artifact.json");if(Object.keys(row.fileDigests).length!==names.size||Object.keys(row.fileBytes).length!==names.size||[...names].some(name=>!Object.hasOwn(row.fileDigests!,name)||!Object.hasOwn(row.fileBytes!,name)||!/^[a-f0-9]{64}$/u.test(row.fileDigests![name]!)||!Number.isSafeInteger(row.fileBytes![name])||row.fileBytes![name]!<0))throw Error("Complete browser support digests required");return row;});
 const recheck=()=>held.recheck();await recheck();const result=await body(Object.freeze(members),held.control,recheck);await recheck();return result;
}
/** 📋️ Projects the exact ordinary release support requests as DATA without granting custody. */
export function localSiteBrowserSupportRequestsV1(workspace:string):readonly RepositoryArtifactRequestV1[]{
 const modules=builtPluginModulesRootIn(workspace,"release"),policy=artifactsStorageSchema.definitions.Protocol.const;
 return Object.freeze([{path:join(modules,PREVIEW2_VENDOR_RELATIVE),owner:"browser-support:preview2"},{path:join(modules,MODULE_SHARD_DIRECTORY),owner:"browser-support:shard"}].map(row=>Object.freeze({version:1 as const,...row,maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles})));
}
/** 🔐️ Holds the exact selected ordinary release models and browser artifacts through a site publication. */
export async function withLocalSiteBrowserGroupV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,entries:readonly DeployedRegistryEntryV1[],selected:readonly string[],body:(recheck:()=>Promise<void>,control:ResourceLeaseControl,requests:readonly RepositoryArtifactRequestV1[],cores:readonly LocalSiteBrowserCoreV1[],startup:readonly LocalSiteStartupRowV1[])=>Promise<T>,withSupport?:LocalSiteSupportScopeV1<T>,pinned?:PinnedLocalSiteSourceV1,pages=false):Promise<T>{
 requirePinnedLocalSiteSelectionV1(invocation,pinned);if(pinned)requireIssuedResourceControlDescendantV1(pinned.control,control);
 if(!selected.length||new Set(selected).size!==selected.length||typeof body!=="function")throw Error("Exact local-site browser selection required");
 const owners=selected.map(id=>{const found=entries.filter(row=>row.pluginId===id);if(found.length!==1)throw Error("Unique selected browser owner required");return found[0]!;});
 const inventory=registryModuleDirectories(entries),models:ComponentModelV1[]=[];
 const retain=async(index:number,phase:ResourceLeaseControl):Promise<T>=>{
  if(index<owners.length){const owner=owners[index]!;return withComponentModelV1(workspace,invocation,{version:1,mode:"release",pluginId:owner.pluginId,cratePath:owner.cratePath},phase,async model=>{models.push(model);try{return await retain(index+1,model.control)}finally{models.pop()}});}
  const modules=builtPluginModulesRootIn(workspace,"release"),policy=artifactsStorageSchema.definitions.Protocol.const;
  const rows=owners.map((owner,i)=>{const directory=moduleDirectoryName(owner.pluginId,inventory);return{owner,model:models[i]!,directory,path:join(modules,directory),proof:join(modules,".r",directory)};});
  const requests=rows.flatMap(row=>[{version:1 as const,path:row.path,owner:componentModuleOwnerV1(row.owner.cratePath),maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles},{version:1 as const,path:row.proof,owner:"browser-receipt:"+row.owner.cratePath,maximumBytes:maximumEvidenceBytes,maximumFiles:1}]);
  const supportRequests=localSiteBrowserSupportRequestsV1(workspace);requests.push(...supportRequests);
  return withRepositoryCacheStoreV1(workspace,"products",invocation,phase,(store,storePhase)=>withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:storePhase,requests,retainFileDigests:true},group=>{const run=()=>withRepositoryArtifactGroupTaskV1(group,invocation,async held=>{
   const verifiedCores:LocalSiteBrowserCoreV1[]=[];
   for(const row of rows){
    const artifact=held.artifacts.find(item=>item.path===row.path),proof=held.artifacts.find(item=>item.path===row.proof);
    if(!artifact||!proof||JSON.stringify(proof.files)!==JSON.stringify(["receipt.json"]))throw Error("Exact local-site browser artifacts required");
    const read=(name:string)=>readArtifactBytesV1(join(artifact.path,name),maximumEvidenceBytes,held.control.signal);
    const receipt=JSON.parse(decode(await readArtifactBytesV1(join(proof.path,"receipt.json"),maximumEvidenceBytes,held.control.signal)));
    const model=row.model,identity={owner:componentModuleOwnerV1(row.owner.cratePath),plugin:row.owner.pluginId,package:row.owner.packageName,profile:"release" as const,sourceTreeDigest:model.receipt.sourceTreeDigest,provenanceSha256:model.receipt.provenanceSha256,sourceCutDigest:null};
    if(model.receipt.packageId!==row.owner.packageId||!verifyInspectedBrowserReceiptV1(artifact.files,artifact.fileDigests,artifact.fileBytes,receipt,identity,held.control.signal))throw Error("Local-site browser receipt differs");
    const base=row.owner.packageName.replaceAll("-","_"),transpile=JSON.parse(decode(await read("🧾️transpile.json"))),cores=artifact.files.filter(name=>name.startsWith(base+".core")&&name.endsWith(".wasm"));
    if(!artifact.files.includes(base+".js"))throw Error("Local-site browser binding is absent");
    const coreFiles=cores.map(path=>({path,bytes:artifact.fileBytes![path]!,sha256:artifact.fileDigests![path]!}));
    const verified=verifyOrdinaryBrowserBindingV1({pluginId:row.owner.pluginId,receipt:Buffer.from(encodeComponentReceiptV1(model.receipt)),sources:await readArtifactBytesV1(join(model.root,COMPONENT_SOURCES_FILE),maximumEvidenceBytes,held.control.signal),descriptor:await readArtifactBytesV1(model.descriptor,maximumEvidenceBytes,held.control.signal),pack:await readArtifactBytesV1(model.descriptorPack,maximumEvidenceBytes,held.control.signal),rawComponentSha256:model.receipt.wasmSha256,base},{root:artifact.path,receipt:await read(COMPONENT_RECEIPT_FILE),sources:await read(COMPONENT_SOURCES_FILE),descriptor:await read("🔣️.json"),pack:await read("🛂️.descriptor.semio")},transpile,coreFiles);
    for(const core of verified) verifiedCores.push(Object.freeze({...core,directory:row.directory,role:row.owner.role}));
   }
   for(const owner of ["browser-support:preview2","browser-support:shard"])if(!held.artifacts.some(item=>item.owner===owner&&item.files.length>0))throw Error("Complete local-site browser support required");
   let startup:readonly LocalSiteStartupRowV1[]=[];
   if(pages){
    const sources=productionBrowserSources(workspace,{version:1,profile:"release",components:owners.map(owner=>({pluginId:owner.pluginId,role:owner.role,cratePath:owner.cratePath,directoryName:owner.directoryName}))}).filter(source=>requests.some(request=>request.path===source.root&&request.owner===source.owner));
    if(sources.length!==rows.length+2)throw Error("Exact held startup source roster required");
    startup=await projectLocalSiteStartupV1(sources,held.artifacts,(root,name)=>readArtifactBytesV1(join(root,name),policy.maximumOutputBytes,held.control.signal));
   }
   const withProof=pinned?(body:(recheck:()=>Promise<void>)=>Promise<T>)=>withFrozenLocalSiteHeldModelsV1(invocation,held.control,pinned.lane,models,body):(body:(recheck:()=>Promise<void>)=>Promise<T>)=>withLocalSiteSourceProofV1(workspace,models,process.env.SEMIO_LOCAL_SITE_SOURCE_SNAPSHOT,held.control.signal,body);
   return withProof(async sourceRecheck=>{
    const recheck=async()=>{await held.recheck();await sourceRecheck();};
    await recheck();const result=await body(recheck,held.control,requests,Object.freeze(verifiedCores),startup);await recheck();return result;
   });
  });return withSupport?withSupport(group,run):run();}));
 };
 return retain(0,control);
}
