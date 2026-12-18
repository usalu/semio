import { refuseCachingV1 } from "../../../../../../📖️texts/🟦️.ts";
import type{ScriptInvocation}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{repositoryCacheImagePublicationOptionsV1,prepareRepositoryDependencyBootstrapV1}from"../🟦️.ts";
import{observeRepositoryDependencyMaintenanceParentV1}from"../📸️observation/🟦️.ts";
import{retireObsoleteRepositoryDependencyGenerationsV1}from"./♻️retirement/🟦️.ts";
import{observeRepositoryDependencyBootstrapFundingV1,reconcileRepositoryDependencyBootstrapFundingV1,retryWhileDependencyStoreBusyV1,retryWhileDependencyFundingMovesV1,dependencyStoreWaitPortsForV1,dependencyStoreShelteredByAncestorV1,observeDependencyStoreHoldersV1,readRepositoryDependencyFundingCurrentV1,dependencyStoreVerdictV1,withDependencyStoreWaitBoundV1,DEPENDENCY_STORE_WAIT_V1}from"./💰️funding/🟦️.ts";
import{sayCachingV1}from"../../../../../../📖️texts/🟦️.ts";
import{publishObservedNativePlatformImageV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📤️publication/🌐️platform/🟦️.ts";
import{readNativeImageRetirementFileV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📄️retirement-file/🟦️.ts";
import{join}from"node:path";
import{lstatSync}from"node:fs";
import{isRepoErrorV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import metadataSchema from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧬️schema/🔣️.json"with{type:"json"};
/** 🛠️ Reconciles pending publication and existing dependency envelopes before ordinary setup reads; `revalidate` is asked once the exclusive custody is held and before the long preparation, so a store that a sibling funded and sealed while this run waited is not funded again. */
export async function setupRepositoryDependencyPublicationV1(invocation:ScriptInvocation,control:ResourceLeaseControl,revalidate?:()=>Promise<boolean>):Promise<void>{
 const options=repositoryCacheImagePublicationOptionsV1(invocation,control,"dependencies");checkResourceLeaseControl(control);
 let record:ReturnType<typeof readNativeImageRetirementFileV1>;try{record=readNativeImageRetirementFileV1(join(options.directory,"image.json"),4096);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}
 checkResourceLeaseControl(control);const receipt=JSON.parse(record.bytes.toString()),currentEnvelope=receipt.filesystemBytes===options.filesystemBytes&&receipt.maximumPhysicalBytes===options.maximumPhysicalBytes;let pending=false;try{lstatSync(join(options.directory,metadataSchema.definitions.Slot.const.directory));pending=true;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
 const sheltering=dependencyStoreShelteredByAncestorV1(observeDependencyStoreHoldersV1(options.leaseDirectory,"native-fixed-image:"+options.directory));
 if(sheltering&&currentEnvelope&&!pending&&readRepositoryDependencyFundingCurrentV1(options,()=>checkResourceLeaseControl(control))){sayCachingV1("dependency-store.current-under-ancestor",{pid:sheltering.pid,command:sheltering.command,since:new Date(sheltering.sinceMs).toISOString()});checkResourceLeaseControl(control);return;}

 const holders=observeDependencyStoreHoldersV1(options.leaseDirectory,"native-fixed-image:"+options.directory),verdict=dependencyStoreVerdictV1({envelope:currentEnvelope,pending,funding:readRepositoryDependencyFundingCurrentV1(options,()=>checkResourceLeaseControl(control)),holders});
 if(verdict==="occupied"){const first=holders.live[0]!;sayCachingV1("dependency-store.verified-shared",{count:holders.live.length,pid:first.pid,command:first.command,since:new Date(first.sinceMs).toISOString()});checkResourceLeaseControl(control);return;}
 const maintain=async():Promise<void>=>{
 let funding=await observeRepositoryDependencyBootstrapFundingV1(invocation,control);if(funding.presence==="initial-empty"){if(!currentEnvelope||pending)throw refuseCachingV1("invalid","storage.only-genuine-current-empty-initialization-may-reach");checkResourceLeaseControl(control);return;}const currentMarker=funding.marker,transition=funding.state.allocations.find(row=>row.funding&&(row.funding.phase==="reserved"||row.id!==currentMarker?.allocation));
 if(transition||funding.markerIntent){if(!currentEnvelope)throw refuseCachingV1("failed","storage.interrupted-funding-requires-its-exact-current-published");if(pending){await publishObservedNativePlatformImageV1(options);pending=false;}await reconcileRepositoryDependencyBootstrapFundingV1(invocation,control);funding=await observeRepositoryDependencyBootstrapFundingV1(invocation,control);if(funding.presence!=="present")throw refuseCachingV1("failed","storage.interrupted-funding-lost-its-actual-committed-associatio");}
 const retained=(observed:Awaited<ReturnType<typeof observeRepositoryDependencyBootstrapFundingV1>>)=>{
  if(observed.presence!=="present")throw refuseCachingV1("invalid","storage.actual-retained-dependencies-funding-required-before-pro");
  const row=observed.state.allocations[0];
  if(observed.state.allocations.length!==1||!row||row.kind!=="artifact-publication"||row.phase!=="committed"||row.child||row.owner!==observed.marker?.owner||row.id!==observed.marker?.allocation||row.bytes!==observed.marker?.bytes||row.bytes>options.filesystemBytes)throw refuseCachingV1("invalid","storage.actual-retained-dependencies-funding-required-before-pro");
  return row;
 };
 if(currentEnvelope&&retained(funding).bytes<options.filesystemBytes){
  if(pending){await publishObservedNativePlatformImageV1(options);pending=false;}
  await reconcileRepositoryDependencyBootstrapFundingV1(invocation,control);
  if(retained(await observeRepositoryDependencyBootstrapFundingV1(invocation,control)).bytes!==options.filesystemBytes)throw refuseCachingV1("invalid","storage.current-dependencies-reservation-did-not-reach-its");
 }else retained(funding);
 if(revalidate&&await revalidate()){sayCachingV1("dependency-store.sealed-current");checkResourceLeaseControl(control);return;}
 sayCachingV1("dependency-store.preparing");
 await retryWhileDependencyFundingMovesV1(control,()=>retryWhileDependencyStoreBusyV1(control,async()=>{const parent=await observeRepositoryDependencyMaintenanceParentV1(invocation,control),prepared=await prepareRepositoryDependencyBootstrapV1(invocation,control,{version:1,purpose:"prepare-current-dependency-bootstrap",parent:parent.parent});if(!prepared||typeof prepared!=="object"||!("acquired"in prepared))throw refuseCachingV1("invalid","storage.genuine-dependency-bootstrap-producer-result-required");return prepared.acquired===true?Object.freeze({acquired:true as const,value:prepared}):Object.freeze({acquired:false as const});},dependencyStoreWaitPortsForV1(()=>({directory:options.leaseDirectory,resource:"native-fixed-image:"+options.directory}))));checkResourceLeaseControl(control);
 await retireObsoleteRepositoryDependencyGenerationsV1(invocation,control);checkResourceLeaseControl(control);
 if(!currentEnvelope||pending)await publishObservedNativePlatformImageV1(options);checkResourceLeaseControl(control);
 await reconcileRepositoryDependencyBootstrapFundingV1(invocation,control);checkResourceLeaseControl(control);
 };
 if(verdict==="unverified")return maintain();
 try{await withDependencyStoreWaitBoundV1(DEPENDENCY_STORE_WAIT_V1.verifiedMaintenanceMilliseconds,maintain);}catch(error){if(isRepoErrorV1(error)&&error.key==="caching.dependency-store.busy-timeout"){sayCachingV1("dependency-store.maintenance-deferred",{seconds:Number(error.values.seconds)},"warn");return;}throw error;}
}
/** 🧷️ The sealed stamp of the funded dependency store: the key of the installed sources and generations, derived, read and sealed in the file below the workspace root that belongs to the store alone. */
export type DependencyStoreStampPortsV1=Readonly<{key(root:string):Readonly<{key:string;source:string}>|undefined;sealed(root:string):string|undefined|Promise<string|undefined>;seal(root:string,key:string):void|Promise<void>;bypassed:boolean}>;
/** 👁️ The lock-free evidence of the published image: whether its envelope is the current one, whether a publication is pending and whether its funding marker is current. */
export type DependencyStoreEvidencePortsV1=Readonly<{envelope():boolean;pending():boolean;funding():boolean}>;
/** 🔌️ The evidence of the real image, read the way `setupRepositoryDependencyPublicationV1` reads it. */
export function dependencyStoreEvidenceV1(options:Readonly<{directory:string;filesystemBytes:number;maximumPhysicalBytes:number}>,check:()=>void):DependencyStoreEvidencePortsV1{
 return Object.freeze({
  envelope:()=>{const receipt=JSON.parse(readNativeImageRetirementFileV1(join(options.directory,"image.json"),4096).bytes.toString());check();return receipt.filesystemBytes===options.filesystemBytes&&receipt.maximumPhysicalBytes===options.maximumPhysicalBytes;},
  pending:()=>{try{lstatSync(join(options.directory,metadataSchema.definitions.Slot.const.directory));return true;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;return false;}},
  funding:()=>readRepositoryDependencyFundingCurrentV1(options,check)
 });
}
/** 🔏️ Whether the funded store is provably current without any access to the image: envelope, pending slot, funding marker and the sealed stamp all vouch for it, so setup funds nothing and holds nothing. Otherwise `seal` records the stamp after the complete funding succeeded, only when the sources did not move meanwhile. */
export async function beginSealedDependencySetupV1(root:string,evidence:DependencyStoreEvidencePortsV1,stamp:DependencyStoreStampPortsV1):Promise<Readonly<{current:boolean;seal():Promise<void>}>>{
 const before=stamp.key(root),idle=Object.freeze({current:false,seal:async()=>{}});
 if(before===undefined||stamp.bypassed)return idle;
 const unsealed=Object.freeze({current:false,seal:async()=>{const after=stamp.key(root);if(after!==undefined&&after.source===before.source)try{await stamp.seal(root,after.key);}catch{}}});
 try{return evidence.envelope()&&!evidence.pending()&&evidence.funding()&&await stamp.sealed(root)===before.key?Object.freeze({current:true,seal:async()=>{}}):unsealed;}catch{return unsealed;}
}
