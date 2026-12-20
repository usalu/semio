import{machinePathV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {syncNativeDirectoryMetadataV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/🟦️.ts";
import { physicalSourceOriginV1, type PhysicalSourceModuleMetaV1, captureBoundedSourceRevisionV1, implementationPinnedV1 } from "../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import { fileURLToPath } from "node:url";
import type importedSchema from "../🧬️schema/🔣️.json";
import { type RepositoryCachePartitionIdV1, repositoryCacheBudgetV1, requireRepositoryCachePartitionV1 } from "../../../🟦️.ts";
import { type NativeImageStorageV1, type NativeImageMaintenanceCustodyV1, requireNativeStoragePathV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { type ResourceLeaseControl, checkResourceLeaseControl, acquireQueuedResourceLease } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { removalOnlyNativeStoragePortV1, type NativeStoragePortV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️port/🟦️.ts";
import { type NativeStorageReservationV1, acquireNativeStorageOwnerV1, recoverNativeStorageReservationV1, observeNativeStorageStateV1, regrowNativeStorageAllocationV1, rebudgetNativeStorageAllocationV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import { nativeRecomputableRetirementVerdictV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts";
import { join } from "node:path";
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
 const declaration=requireRepositoryCachePartitionV1(repositoryCacheBudgetV1(workspace),id),label=id==="tools"?"tooling":id,owner="repository:"+label+"-store",leaseDirectory=machinePathV1(workspace,".cache/b/l/m/data"),policy={version:1 as const,root:image.root,leaseDirectory,capacityBytes:declaration.capacityBytes,maximumWorkspaceBytes:declaration.filesystemBytes,maximumArtifactBytes:declaration.maximumArtifactBytes};
 return Object.freeze({declaration,label,owner,leaseDirectory,policy,receipt:requireNativeStoragePathV1(image.root,join(image.root,label+".json"))});
}
const chargeTexts=Object.freeze({healed:{en:"Cache charge of <partition> was stale (<receipt> bytes against <policy> bytes of the recorded capacity) and held by no owner: re-quoted from the recorded capacity under exclusive custody",de:"Die Cache-Belastung von <partition> war veraltet (<receipt> Bytes gegen <policy> Bytes der erfassten Kapazität) und wurde von keinem Eigentümer gehalten: aus der erfassten Kapazität unter exklusiver Obhut neu bemessen"},requote:{en:"Cache charge of <partition> follows the regrown image: <from> -> <to> bytes (same owner and allocation), re-quoted under exclusive custody",de:"Cache-Belastung von <partition> folgt dem gewachsenen Image: <from> -> <to> Bytes (gleicher Eigentümer und gleiche Belegung), unter exklusiver Obhut neu bemessen"},stale:{en:"Cache charge receipt of <partition> quotes <receipt> bytes but the policy is <policy> bytes; the journal holds no row of the same owner and allocation, so it is not re-quoted. The opening continues and the collector refuses this partition. Run repo-cache-reset:cache-reset-<partition> to rebuild it",de:"Der Cache-Belastungsbeleg von <partition> nennt <receipt> Bytes, die Richtlinie aber <policy> Bytes; das Journal führt keine Zeile mit gleichem Eigentümer und gleicher Belegung, daher wird er nicht neu bemessen. Das Öffnen läuft weiter und der Sammler verweigert diese Partition. Führe repo-cache-reset:cache-reset-<partition> aus, um ihn neu aufzubauen"},deferred:{en:"Cache charge receipt of <partition> quotes <receipt> bytes but the policy is <policy> bytes; the image is in use, so the re-quote is skipped and tried at the next opening",de:"Der Cache-Belastungsbeleg von <partition> nennt <receipt> Bytes, die Richtlinie aber <policy> Bytes; das Image ist in Benutzung, daher wird die Neubemessung übersprungen und beim nächsten Öffnen versucht"}});
const chargeText=(row:{en:string;de:string},values:Readonly<Record<string,string>>)=>[row.en,row.de].map(text=>text.replace(/<([a-z]+)>/gu,(whole,name)=>values[name]??whole)).join(" / ");
type ChargeRowV1={version:1;allocation:string;owner:string;bytes:number};
function readChargeV1(receipt:string,owner:string):ChargeRowV1|undefined{if(!existsSync(receipt))return undefined;const file=lstatSync(receipt);if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.size>2048)throw refuseCachingV1("invalid","storage.original-cache-charge-receipt-required");const row=JSON.parse(readFileSync(receipt,"utf8"));if(validateJsonSchemaSubset(schema,row).length||row.owner!==owner)return undefined;return row as ChargeRowV1;}
/** 🏷️ How a re-quote ended: settled, already agreeing, impossible without a matching journal row, or skipped because the image custody was not free. */
export type RepositoryCacheChargeRequoteV1="requoted"|"current"|"foreign"|"busy";
/** 🔎️ Tells whether the receipt of this partition quotes another size than the current policy for the same owner: the mark of an in-place regrow that left the charge behind. A foreign or malformed receipt is not stale, it stays a refusal of the reservation. */
export function repositoryCacheChargeStaleV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1):boolean{return repositoryCacheChargeDriftV1(workspace,id,image)!==undefined;}
/** 🧮️ Names the two numbers of a stale charge: the bytes the receipt quotes and the bytes the policy wants, or nothing when they agree or the receipt is foreign. */
export function repositoryCacheChargeDriftV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1):Readonly<{receipt:number;policy:number}>|undefined{const context=chargeContextV1(workspace,id,image),row=readChargeV1(context.receipt,context.owner);return row!==undefined&&row.bytes!==context.policy.maximumArtifactBytes?Object.freeze({receipt:row.bytes,policy:context.policy.maximumArtifactBytes}):undefined;}
/** 🔎️ Reports stale partition charges without opening or changing a store. */
export function repositoryCacheChargeDriftsV1(workspace:string):readonly Readonly<{partition:string;receipt:number;policy:number}>[]{const partitions=repositoryCacheBudgetV1(workspace).partitions,rows:{partition:string;receipt:number;policy:number}[]=[];for(const [id,declaration] of Object.entries(partitions)){const label=id==="tools"?"tooling":id,row=readChargeV1(join(declaration.directory,"m",label+".json"),"repository:"+label+"-store");if(row&&row.bytes!==declaration.maximumArtifactBytes)rows.push({partition:id,receipt:row.bytes,policy:declaration.maximumArtifactBytes});}return Object.freeze(rows.map(row=>Object.freeze(row)));}
type RepositoryCacheChargeAuthorizerV1=(held:ResourceLeaseControl,port:NativeStoragePortV1,custody:NativeImageMaintenanceCustodyV1)=>Promise<void>;
/** 📈️ Re-quotes the charge of an in-place regrown image to the current policy as one operation under whole-image exclusive custody: the journal envelope of the same owner and allocation grows (or shrinks) through its closed event, then the receipt is replaced atomically. Without a journal row of the same owner and allocation nothing is changed and the outcome is `foreign`; an image whose custody is not free is `busy` and left alone. The image is consumed: reopen it afterwards. The Products image refuses here: its charge follows only an actual released State through `requoteRepositoryCacheChargeOwnedV1`. */
export async function requoteRepositoryCacheChargeV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,say:(line:string)=>void=line=>{console.error(line);}):Promise<RepositoryCacheChargeRequoteV1>{
 if(id==="products")throw Error("Products re-quote requires actual State release proof");
 return requoteChargeV1(workspace,id,image,control,say,async()=>{});
}
/** 🩹️ Settles a stale non-Products charge before Store enrollment and tells the opener when the maintenance attempt consumed the image. */
export async function healRepositoryCacheChargeV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl):Promise<Readonly<{consumed:boolean}>>{
 checkResourceLeaseControl(control);
 if(id==="products")return{consumed:false};
 const drift=repositoryCacheChargeDriftV1(workspace,id,image);
 if(!drift)return{consumed:false};
 const outcome=await requoteRepositoryCacheChargeV1(workspace,id,image,control);
 const notice=outcome==="busy"?chargeTexts.deferred:outcome==="foreign"?chargeTexts.stale:undefined;
 if(notice)console.error(chargeText(notice,{partition:id,receipt:String(drift.receipt),policy:String(drift.policy)}));
 return{consumed:true};
}
/** 🔏️ Re-quotes one charge like `requoteRepositoryCacheChargeV1` but asks its owner to authorize the entry, the journal change and the receipt replacement under the same exclusive custody; `true` means the receipt now agrees with the policy, `false` that nothing could be changed. */
export async function requoteRepositoryCacheChargeOwnedV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,say:(line:string)=>void,authorize:RepositoryCacheChargeAuthorizerV1):Promise<boolean>{
 if(typeof authorize!=="function")throw Error("Actual charge authorization required");
 const outcome=await requoteChargeV1(workspace,id,image,control,say,authorize);
 return outcome==="requoted"||outcome==="current";
}
async function requoteChargeV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,say:(line:string)=>void,authorize:RepositoryCacheChargeAuthorizerV1):Promise<RepositoryCacheChargeRequoteV1>{
 checkResourceLeaseControl(control);const{owner,policy,receipt}=chargeContextV1(workspace,id,image);
 const result=await image.withExclusiveMaintenance({version:1,wait:false},async(port,custody)=>{
  if(custody.kind!=="kernel-ex")throw Error("Actual cache charge re-quote EX required");const held=custody.control,verify=()=>checkResourceLeaseControl(held);verify();await authorize(held,port,custody);verify();
  const previous=readChargeV1(receipt,owner);if(!previous)return"foreign"as const;if(previous.bytes===policy.maximumArtifactBytes)return"current"as const;
  const state=await observeNativeStorageStateV1({policy,control:held,port});verify();const rows=state.allocations.filter(row=>row.owner===owner),row=rows[0];if(rows.length!==1||!row||row.id!==previous.allocation||row.kind!=="artifact-publication"||row.phase!=="committed")return"foreign"as const;
  const backing=await port.observe(policy,held);verify();if(!backing)throw Error("Actual cache backing required");
  await authorize(held,port,custody);verify();
  if(row.bytes!==policy.maximumArtifactBytes){const request={version:1 as const,expectedSequence:state.sequence,allocation:row,bytes:policy.maximumArtifactBytes},options={policy,control:held,port,proof:custody.proof,proofControl:held,backingIdentity:backing.identity,request};if(row.bytes<policy.maximumArtifactBytes)await regrowNativeStorageAllocationV1(options);else await rebudgetNativeStorageAllocationV1(options);}
  await authorize(held,port,custody);verify();say(chargeText(chargeTexts.requote,{partition:id,from:String(previous.bytes),to:String(policy.maximumArtifactBytes)}));
  const temporary=requireNativeStoragePathV1(image.root,receipt+"~"+randomBytes(8).toString("hex"));
  try{writeFileSync(temporary,JSON.stringify({version:1,allocation:row.id,owner,bytes:policy.maximumArtifactBytes})+"\n",{flag:"wx"});const fd=openSync(temporary,"r+");try{fsyncSync(fd);}finally{closeSync(fd);}verify();if(readChargeV1(receipt,owner)?.bytes!==previous.bytes)throw Error("Cache charge receipt changed before re-quote");renameSync(temporary,receipt);await port.syncMetadata(backing,image.root,held);}finally{rmSync(temporary,{force:true});}
  verify();await port.recheck(backing,held);return"requoted"as const;
 });
 checkResourceLeaseControl(control);return result.acquired?result.value:"busy";
}
/** ➖️ The artifact charge one partition quotes: the Products charge yields every held persistent State charge of its journal, every other partition quotes its whole policy ceiling. */
export function repositoryCacheArtifactBytesV1(id:RepositoryCachePartitionIdV1,maximumArtifactBytes:number,allocations:readonly Readonly<{kind:string;bytes:number}>[]):number{return id==="products"?maximumArtifactBytes-allocations.filter(row=>row.kind==="persistent-state").reduce((sum,row)=>sum+row.bytes,0):maximumArtifactBytes;}
/** 🏷️ How the receipt of one charge stands to the journal and the recorded capacity: agreeing, stale with no holder (to be re-quoted), stale while a State or an unsettled row holds it (never re-quoted), or foreign to the journal row (never re-quoted). */
export type RepositoryCacheChargeVerdictV1="agrees"|"free"|"held"|"foreign";
/** 🩺️ Judges one receipt against the committed journal and the charge the recorded capacity quotes. Pure and language-agnostic: the owner's rows must be exactly the receipt's committed artifact-publication allocation (else `foreign`); the same bytes `agree`; another figure is `held` while any persistent State row or any unsettled row exists and `free` otherwise.
 * @see ./🧪️tests/heal.json */
export function repositoryCacheChargeVerdictV1(input:Readonly<{owner:string;receipt:Readonly<{allocation:string;bytes:number}>;expectedBytes:number;allocations:readonly Readonly<{id:string;owner:string;kind:string;phase:string;bytes:number}>[]}>):RepositoryCacheChargeVerdictV1{
 const rows=input.allocations.filter(row=>row.owner===input.owner),row=rows[0];
 if(rows.length!==1||!row||row.id!==input.receipt.allocation||row.kind!=="artifact-publication"||row.phase!=="committed")return"foreign";
 if(input.receipt.bytes===input.expectedBytes)return"agrees";
 return input.allocations.some(item=>item.kind==="persistent-state"||item.phase!=="committed")?"held":"free";
}
/** 🩹️ How one opening settled a stale charge: `agrees` and `held` and `foreign` leave the image untouched, `healed` and `busy` consumed it (exclusive custody was entered), so the caller reopens it. */
export type RepositoryCacheChargeHealV1=Readonly<{outcome:"agrees"|"held"|"foreign"|"healed"|"busy";consumed:boolean}>;
/** 🩹️ Self-heals the receipt of one partition at opening: when it quotes another size than the recorded capacity gives and no State or unsettled row holds it, the journal envelope and the receipt are re-quoted from the recorded capacity under whole-image exclusive custody with an audit line; the verdict is re-judged under that custody. A held or foreign charge, and an image another process still uses, are left for the typed refusal of the reservation. */
export async function reconcileRepositoryCacheChargeV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,say:(line:string)=>void=line=>{console.error(line);}):Promise<RepositoryCacheChargeHealV1>{
 checkResourceLeaseControl(control);const{policy,owner,receipt}=chargeContextV1(workspace,id,image),previous=readChargeV1(receipt,owner);
 const judge=async(actual:ResourceLeaseControl,port:NativeStoragePortV1)=>{const allocations=(await observeNativeStorageStateV1({policy,control:actual,port})).allocations;return repositoryCacheChargeVerdictV1({owner,receipt:previous!,expectedBytes:repositoryCacheArtifactBytesV1(id,policy.maximumArtifactBytes,allocations),allocations});};
 if(!previous)return{outcome:"agrees",consumed:false};
 const verdict=await judge(control,image.port);
 if(verdict!=="free")return{outcome:verdict,consumed:false};
 let held=false;
 const outcome=await requoteChargeV1(workspace,id,image,control,()=>{},async(actual,port)=>{if(await judge(actual,port)!=="free"){held=true;throw Error("Cache charge became held before its re-quote");}}).catch(error=>{if(held)return"held" as const;throw error;});
 if(outcome==="requoted")say(chargeText(chargeTexts.healed,{partition:id,receipt:String(previous.bytes),policy:String(policy.maximumArtifactBytes)}));
 return{outcome:outcome==="requoted"?"healed":outcome==="current"?"agrees":outcome==="foreign"?"foreign":outcome==="busy"?"busy":"held",consumed:true};
}
/** 🎟️ Recovers the original shared partition charge (its policy derivation repeats `chargeContextV1` on purpose: the charge-order law extracts this function whole). under unchanged enforcing image custody. */
export async function repositoryCacheStoreReservationV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl,existingOnly=false,removalOnly=false):Promise<NativeStorageReservationV1>{
 checkResourceLeaseControl(control);existingOnly||=removalOnly;const port=removalOnly?removalOnlyNativeStoragePortV1(image.port):image.port;await image.recheck();const declaration=requireRepositoryCachePartitionV1(repositoryCacheBudgetV1(workspace),id),label=id==="tools"?"tooling":id,owner="repository:"+label+"-store",leaseDirectory=machinePathV1(workspace,".cache/b/l/m/data"),policy={version:1 as const,root:image.root,leaseDirectory,capacityBytes:declaration.capacityBytes,maximumWorkspaceBytes:declaration.filesystemBytes,maximumArtifactBytes:declaration.maximumArtifactBytes},receipt=requireNativeStoragePathV1(image.root,join(image.root,label+".json")),artifactBytes=id==="products"?repositoryCacheArtifactBytesV1(id,policy.maximumArtifactBytes,(await observeNativeStorageStateV1({policy,control,port})).allocations):policy.maximumArtifactBytes;

 const quote=()=>{if(!existsSync(receipt))return;const file=lstatSync(receipt);if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.size>2048)throw refuseCachingV1("invalid","storage.original-cache-charge-receipt-required");const row=JSON.parse(readFileSync(receipt,"utf8"));if(validateJsonSchemaSubset(schema,row).length||row.owner!==owner)throw refuseCachingV1("invalid","storage.original-cache-charge-receipt-required");if(row.bytes!==artifactBytes)throw refuseCachingV1("invalid","storage.original-cache-charge-disagrees-with-global-policy",{partition:id,receipt:String(row.bytes),policy:String(artifactBytes)});return row as{allocation:string;owner:string;bytes:number};},expected=quote();if(existingOnly&&!expected)throw refuseCachingV1("invalid","storage.original-existing-cache-charge-receipt-required");
 const acquire=(wanted?:string)=>acquireNativeStorageOwnerV1({policy,control,port,owner,kind:"artifact-publication",bytes:artifactBytes,...(wanted?{expectedAllocation:wanted}:{})});
 let orphan:string|undefined,storage:NativeStorageReservationV1;
 if(existingOnly)storage=await recoverNativeStorageReservationV1({policy,control,port,id:expected!.allocation});
 else{
  let wanted=expected?.allocation;
  if(expected&&!(await observeNativeStorageStateV1({policy,control,port})).allocations.some(row=>row.owner===owner)){orphan=wanted;wanted=undefined;console.error("Cache charge receipt of "+id+" names an allocation that the journal no longer holds (the journal was retired with a stale generation); the receipt is replaced by a fresh charge / Der Cache-Belastungsbeleg von "+id+" nennt eine Belegung, die das Journal nicht mehr führt (das Journal wurde mit einer veralteten Generation zurückgezogen); der Beleg wird durch eine neue Belastung ersetzt");}
  storage=await acquire(wanted);
 }
 if(storage.allocation.owner!==owner||storage.allocation.kind!=="artifact-publication"||storage.allocation.bytes!==artifactBytes||storage.allocation.phase!=="committed")throw refuseCachingV1("failed","storage.original-cache-allocation-refused");await storage.recheck();
 if(expected&&orphan===undefined){if(quote()?.allocation!==storage.allocation.id)throw Error(existingOnly?"Original existing cache charge changed":"Original cache charge disagrees with durable allocation");await storage.recheck();await image.recheck();checkResourceLeaseControl(control);return storage;}
 const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"repository-cache-charge:"+image.root,mode:"exclusive",owner:randomBytes(8).toString("hex"),signal:control.signal,control});
 try{const current=quote();if(current&&current.allocation!==storage.allocation.id&&current.allocation!==orphan)throw refuseCachingV1("invalid","storage.original-cache-charge-disagrees-with-durable-allocation");if(!current||current.allocation!==storage.allocation.id){const temporary=requireNativeStoragePathV1(image.root,receipt+"~"+randomBytes(8).toString("hex"));try{writeFileSync(temporary,JSON.stringify({version:1,allocation:storage.allocation.id,owner,bytes:storage.allocation.bytes})+"\n",{flag:"wx"});const fd=openSync(temporary,"r+");try{fsyncSync(fd);}finally{closeSync(fd);}renameSync(temporary,receipt);await syncNativeDirectoryMetadataV1(image.root,image.root,control);}finally{rmSync(temporary,{force:true});}}}finally{lease.release();}
 await storage.recheck();await image.recheck();checkResourceLeaseControl(control);return storage;
}
/** 🛤️ Recovers the original charge of every build lane row of a whole home journal (one committed `compiler-workspace` allocation per lane, no other row), the reservations a multi-lane whole retirement captures. */
export async function repositoryCacheLaneReservationsV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl):Promise<readonly NativeStorageReservationV1[]>{
 checkResourceLeaseControl(control);await image.recheck();const{policy}=chargeContextV1(workspace,id,image),state=await observeNativeStorageStateV1({policy,control,port:image.port});
 if(!state.allocations.length||state.allocations.some(row=>row.kind!=="compiler-workspace"||row.phase!=="committed"))throw refuseCachingV1("invalid","storage.original-lane-charges-required");
 const reservations:NativeStorageReservationV1[]=[];for(const row of state.allocations)reservations.push(await recoverNativeStorageReservationV1({policy,control,port:image.port,id:row.id}));
 for(const reservation of reservations)await reservation.recheck();await image.recheck();checkResourceLeaseControl(control);return Object.freeze(reservations);
}
/** 🧭️ Recovers the charges a whole retirement of one recomputable partition captures from what its journal really holds: build lane charges (one `compiler-workspace` row, or several) are recovered row by row, the one store charge through its owner; a journal that holds anything else refuses. Never acquires a charge, so retiring a partition that already holds content never asks the partition for room it cannot give. @see ./🧪️tests/retirement-reservations.json */
export async function repositoryCacheRetirementReservationsV1(workspace:string,id:RepositoryCachePartitionIdV1,image:NativeImageStorageV1,control:ResourceLeaseControl):Promise<readonly NativeStorageReservationV1[]>{
 checkResourceLeaseControl(control);const{policy}=chargeContextV1(workspace,id,image),rows=(await observeNativeStorageStateV1({policy,control,port:image.port})).allocations,verdict=nativeRecomputableRetirementVerdictV1(rows);
 if(verdict==="lane-charges"||verdict==="admitted"&&rows[0]?.kind==="compiler-workspace")return repositoryCacheLaneReservationsV1(workspace,id,image,control);
 if(verdict==="admitted")return[await repositoryCacheStoreReservationV1(workspace,id,image,control,false)];
 throw refuseCachingV1("invalid","storage.original-lane-charges-required");
}
