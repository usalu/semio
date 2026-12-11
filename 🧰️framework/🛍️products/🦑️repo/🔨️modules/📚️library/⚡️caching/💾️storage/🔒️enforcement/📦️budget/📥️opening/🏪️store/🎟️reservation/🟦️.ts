import{machinePathV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {syncNativeDirectoryMetadataV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/🟦️.ts";
import { physicalSourceOriginV1, type PhysicalSourceModuleMetaV1, captureBoundedSourceRevisionV1, implementationPinnedV1 } from "../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import { fileURLToPath } from "node:url";
import type importedSchema from "../🧬️schema/🔣️.json";
import { type RepositoryCachePartitionIdV1, repositoryCacheBudgetV1 } from "../../../🟦️.ts";
import { type NativeImageStorageV1, requireNativeStoragePathV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { type ResourceLeaseControl, checkResourceLeaseControl, acquireQueuedResourceLease } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { type NativeStorageReservationV1, acquireNativeStorageOwnerV1, recoverNativeStorageReservationV1, observeNativeStorageStateV1, regrowNativeStorageAllocationV1, rebudgetNativeStorageAllocationV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import { join } from "node:path";
import { persistentStateArtifactBudgetV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/💾️state/📋️layout/🟦️.ts";
import { randomBytes } from "node:crypto";
import { existsSync, lstatSync, readFileSync, writeFileSync, openSync, fsyncSync, closeSync, renameSync, rmSync } from "node:fs";
import { staleImplementationV1 } from "../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { refuseCachingV1 } from "../../../../../../📖️texts/🟦️.ts";

const reservationSourceURLV1=new URL(physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),reservationSourceRevisionV1=captureBoundedSourceRevisionV1(fileURLToPath(reservationSourceURLV1),8388608).sha256;
const storeSchemaURLV1=new URL("../🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),storeSchemaCaptureV1=captureBoundedSourceRevisionV1(fileURLToPath(storeSchemaURLV1),65536,true),storeSchemaRevisionV1=storeSchemaCaptureV1.sha256;
/** 📐️ The closed Store schema exactly as pinned by the revisions above; the Store and the charge reservation share this one capture. */
export const schema:typeof importedSchema=JSON.parse(storeSchemaCaptureV1.text??"");
/** 🧷️ Refuses a stale loaded charge reservation or Store schema before retained enrollment or physical opening. */
export function requireCurrentRepositoryCacheStoreSchemaV1():void{if(implementationPinnedV1())return;if(captureBoundedSourceRevisionV1(fileURLToPath(reservationSourceURLV1),8388608).sha256!==reservationSourceRevisionV1||captureBoundedSourceRevisionV1(fileURLToPath(storeSchemaURLV1),65536).sha256!==storeSchemaRevisionV1)throw staleImplementationV1("Stale loaded repository Store implementation; restart required");}
function chargeContextV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1){
 const declaration=repositoryCacheBudgetV1(workspace).partitions[id],label=id==="tools"?"tooling":id,owner="repository:"+label+"-store",leaseDirectory=machinePathV1(workspace,".cache/b/l/m/data"),policy={version:1 as const,root:image.root,leaseDirectory,capacityBytes:declaration.capacityBytes,maximumWorkspaceBytes:declaration.filesystemBytes,maximumArtifactBytes:id==="products"?persistentStateArtifactBudgetV1(declaration.filesystemBytes):declaration.maximumArtifactBytes};
 return Object.freeze({declaration,label,owner,leaseDirectory,policy,receipt:requireNativeStoragePathV1(image.root,join(image.root,label+".json"))});
}
const chargeTexts=Object.freeze({requote:{en:"Cache charge of <partition> follows the regrown image: <from> -> <to> bytes (same owner and allocation), re-quoted under exclusive custody",de:"Cache-Belastung von <partition> folgt dem gewachsenen Image: <from> -> <to> Bytes (gleicher Eigentümer und gleiche Belegung), unter exklusiver Obhut neu bemessen"},foreign:{en:"Cache charge receipt of <partition> belongs to another owner or allocation than the journal; it is foreign and is not re-quoted. Run repo-cache-reset:cache-reset-<partition> to rebuild it",de:"Der Cache-Belastungsbeleg von <partition> gehört einem anderen Eigentümer oder einer anderen Belegung als das Journal; er ist fremd und wird nicht neu bemessen. Führe repo-cache-reset:cache-reset-<partition> aus, um ihn neu aufzubauen"}});
const chargeText=(row:{en:string;de:string},values:Readonly<Record<string,string>>)=>[row.en,row.de].map(text=>text.replace(/<([a-z]+)>/gu,(whole,name)=>values[name]??whole)).join(" / ");
type ChargeRowV1={version:1;allocation:string;owner:string;bytes:number};
function readChargeV1(receipt:string,owner:string):ChargeRowV1|undefined{if(!existsSync(receipt))return undefined;const file=lstatSync(receipt);if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.size>2048)throw refuseCachingV1("invalid","storage.original-cache-charge-receipt-required");const row=JSON.parse(readFileSync(receipt,"utf8"));if(validateJsonSchemaSubset(schema,row).length||row.owner!==owner)return undefined;return row as ChargeRowV1;}
/** 🔎️ Tells whether the receipt of this partition quotes another size than the current policy for the same owner: the mark of an in-place regrow that left the charge behind. A foreign or malformed receipt is not stale, it stays a refusal of the reservation. */
export function repositoryCacheChargeStaleV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1):boolean{const context=chargeContextV1(workspace,id,image),row=readChargeV1(context.receipt,context.owner);return row!==undefined&&row.bytes!==context.policy.maximumArtifactBytes;}
/** 📈️ Re-quotes the charge of an in-place regrown image to the current policy as one operation under whole-image exclusive custody: the journal envelope of the same owner and allocation grows (or shrinks) through its closed event, then the receipt is replaced atomically. A receipt or journal row of another owner or allocation is refused bilingually. The image is consumed: reopen it afterwards. */
export async function requoteRepositoryCacheChargeV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,say:(line:string)=>void=line=>{console.error(line);}):Promise<boolean>{
 checkResourceLeaseControl(control);const{owner,policy,receipt}=chargeContextV1(workspace,id,image),foreign=()=>new Error(chargeText(chargeTexts.foreign,{partition:id}));
 const result=await image.withExclusiveMaintenance({version:1,wait:true},async(port,custody)=>{
  if(custody.kind!=="kernel-ex")throw Error("Actual cache charge re-quote EX required");const held=custody.control,verify=()=>checkResourceLeaseControl(held);verify();
  const previous=readChargeV1(receipt,owner);if(!previous)throw foreign();if(previous.bytes===policy.maximumArtifactBytes)return false;
  const state=await observeNativeStorageStateV1({policy,control:held,port});verify();const rows=state.allocations.filter(row=>row.owner===owner),row=rows[0];if(rows.length!==1||!row||row.id!==previous.allocation||row.kind!=="artifact-publication"||row.phase!=="committed")throw foreign();
  const backing=await port.observe(policy,held);verify();if(!backing)throw Error("Actual cache backing required");
  if(row.bytes!==policy.maximumArtifactBytes){const request={version:1 as const,expectedSequence:state.sequence,allocation:row,bytes:policy.maximumArtifactBytes},options={policy,control:held,port,proof:custody.proof,proofControl:held,backingIdentity:backing.identity,request};if(row.bytes<policy.maximumArtifactBytes)await regrowNativeStorageAllocationV1(options);else await rebudgetNativeStorageAllocationV1(options);}
  verify();say(chargeText(chargeTexts.requote,{partition:id,from:String(previous.bytes),to:String(policy.maximumArtifactBytes)}));
  const temporary=requireNativeStoragePathV1(image.root,receipt+"~"+randomBytes(8).toString("hex"));
  try{writeFileSync(temporary,JSON.stringify({version:1,allocation:row.id,owner,bytes:policy.maximumArtifactBytes})+"\n",{flag:"wx"});const fd=openSync(temporary,"r+");try{fsyncSync(fd);}finally{closeSync(fd);}verify();if(readChargeV1(receipt,owner)?.bytes!==previous.bytes)throw Error("Cache charge receipt changed before re-quote");renameSync(temporary,receipt);await port.syncMetadata(backing,image.root,held);}finally{rmSync(temporary,{force:true});}
  verify();await port.recheck(backing,held);return true;
 });
 checkResourceLeaseControl(control);if(!result.acquired)throw refuseCachingV1("invalid","storage.queued-cache-charge-re-quote-must-acquire");return result.value;
}
/** 🧭️ Opens an elastic partition whose charge a regrow left stale and settles it first: open, detect, close, re-quote under EX, reopen and require the charge to agree. @see ../../📐️layout/🟦️.ts for the Products analogue */
export async function openRepositoryElasticChargeV1(workspace:string,id:RepositoryCachePartitionIdV1,control:ResourceLeaseControl,open:()=>Promise<NativeImageStorageV1>):Promise<NativeImageStorageV1>{
 let image:NativeImageStorageV1|undefined,failed=false;
 try{image=await open();if(!repositoryCacheChargeStaleV1(workspace,id,image))return image;await image.close();image=undefined;image=await open();await requoteRepositoryCacheChargeV1(workspace,id,image,control);await image.close();image=undefined;image=await open();if(repositoryCacheChargeStaleV1(workspace,id,image))throw refuseCachingV1("invalid","storage.cache-charge-re-quote-did-not-settle");return image;}
 catch(error){failed=true;throw error;}finally{if(failed)try{await image?.close();}catch{}}
}
/** 🎟️ Recovers the original shared partition charge (its policy derivation repeats `chargeContextV1` on purpose: the charge-order law extracts this function whole). under unchanged enforcing image custody. */
export async function repositoryCacheStoreReservationV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,existingOnly=false):Promise<NativeStorageReservationV1>{
 checkResourceLeaseControl(control);await image.recheck();const declaration=repositoryCacheBudgetV1(workspace).partitions[id],label=id==="tools"?"tooling":id,owner="repository:"+label+"-store",leaseDirectory=machinePathV1(workspace,".cache/b/l/m/data"),policy={version:1 as const,root:image.root,leaseDirectory,capacityBytes:declaration.capacityBytes,maximumWorkspaceBytes:declaration.filesystemBytes,maximumArtifactBytes:id==="products"?persistentStateArtifactBudgetV1(declaration.filesystemBytes):declaration.maximumArtifactBytes},receipt=requireNativeStoragePathV1(image.root,join(image.root,label+".json"));

 const quote=()=>{if(!existsSync(receipt))return;const file=lstatSync(receipt);if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.size>2048)throw refuseCachingV1("invalid","storage.original-cache-charge-receipt-required");const row=JSON.parse(readFileSync(receipt,"utf8"));if(validateJsonSchemaSubset(schema,row).length||row.owner!==owner||row.bytes!==policy.maximumArtifactBytes)throw refuseCachingV1("invalid","storage.original-cache-charge-disagrees-with-global-policy");return row as{allocation:string;owner:string;bytes:number};},expected=quote();if(existingOnly&&!expected)throw refuseCachingV1("invalid","storage.original-existing-cache-charge-receipt-required");
 const acquire=(wanted?:string)=>acquireNativeStorageOwnerV1({policy,control,port:image.port,owner,kind:"artifact-publication",bytes:policy.maximumArtifactBytes,...(wanted?{expectedAllocation:wanted}:{})});
 let orphan:string|undefined,storage:NativeStorageReservationV1;
 if(existingOnly)storage=await recoverNativeStorageReservationV1({policy,control,port:image.port,id:expected!.allocation});
 else{
  let wanted=expected?.allocation;
  if(expected&&!(await observeNativeStorageStateV1({policy,control,port:image.port})).allocations.some(row=>row.owner===owner)){orphan=wanted;wanted=undefined;console.error("Cache charge receipt of "+id+" names an allocation that the journal no longer holds (the journal was retired with a stale generation); the receipt is replaced by a fresh charge / Der Cache-Belastungsbeleg von "+id+" nennt eine Belegung, die das Journal nicht mehr führt (das Journal wurde mit einer veralteten Generation zurückgezogen); der Beleg wird durch eine neue Belastung ersetzt");}
  storage=await acquire(wanted);
 }
 if(storage.allocation.owner!==owner||storage.allocation.kind!=="artifact-publication"||storage.allocation.bytes!==policy.maximumArtifactBytes||storage.allocation.phase!=="committed")throw refuseCachingV1("failed","storage.original-cache-allocation-refused");await storage.recheck();
 if(expected&&orphan===undefined){if(quote()?.allocation!==storage.allocation.id)throw Error(existingOnly?"Original existing cache charge changed":"Original cache charge disagrees with durable allocation");await storage.recheck();await image.recheck();checkResourceLeaseControl(control);return storage;}
 const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"repository-cache-charge:"+image.root,mode:"exclusive",owner:randomBytes(8).toString("hex"),signal:control.signal,control});
 try{const current=quote();if(current&&current.allocation!==storage.allocation.id&&current.allocation!==orphan)throw refuseCachingV1("invalid","storage.original-cache-charge-disagrees-with-durable-allocation");if(!current||current.allocation!==storage.allocation.id){const temporary=requireNativeStoragePathV1(image.root,receipt+"~"+randomBytes(8).toString("hex"));try{writeFileSync(temporary,JSON.stringify({version:1,allocation:storage.allocation.id,owner,bytes:storage.allocation.bytes})+"\n",{flag:"wx"});const fd=openSync(temporary,"r+");try{fsyncSync(fd);}finally{closeSync(fd);}renameSync(temporary,receipt);await syncNativeDirectoryMetadataV1(image.root,image.root,control);}finally{rmSync(temporary,{force:true});}}}finally{lease.release();}
 await storage.recheck();await image.recheck();checkResourceLeaseControl(control);return storage;
}