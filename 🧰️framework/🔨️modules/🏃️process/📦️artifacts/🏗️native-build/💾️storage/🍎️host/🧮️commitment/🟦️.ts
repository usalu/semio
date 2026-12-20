import { createHash, randomBytes } from "node:crypto";
import { constants, fstatSync, lstatSync, mkdirSync, realpathSync, statfsSync } from "node:fs";
import { open } from "node:fs/promises";
import { userInfo } from "node:os";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { withArtifactDescriptorV1 } from "../../../../../../📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import { acquireQueuedResourceLease, captureResourceLeaseWriterProofV1, checkResourceLeaseControl, requireResourceLeaseWriterProofV1, resourceLeasePathV1, type ResourceLeaseControl } from "../../../../../🔒️leases/🟦️.ts";
import { requireIssuedResourceControlRefinementV1, requireIssuedResourceControlV1 } from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { appendHostCommitmentJournalV1, hostCommitmentLedgerResourceV1, readHostCommitmentJournalV1 } from "../../🍎️image/🧮️commitment/🌍️host-ledger/📤️publication.ts";
import {hostCommitmentChargeBytesV1,requireHostCommitmentRoomV1,type HostCommitmentStateV1} from "../../🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts";
import { nativeImageCommitmentReserveBytesV1 } from "../../🍎️image/🧮️commitment/🟦️.ts";
import { reapAbandonedHostCommitmentsV1 } from "./♻️abandoned.ts";
import { HostCommitmentTargetRefusedV1, type HostCommitmentHeldV1, type HostCommitmentLeftoverV1 } from "./🚧️refusal.ts";
import { syncNativeDirectoryMetadataV1 } from "../../🧾️metadata/🟦️.ts";
import { readDarwinHostContainerIdentityV1 } from "../🪪️identity/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const protocol = schema.$defs.Protocol.const;
declare const commitmentBrand: unique symbol;
/** 🎟️ A scoped proof of one account-owned durable host capacity reservation. */
export type DarwinHostCommitmentV1 = Readonly<{ readonly [commitmentBrand]: true }>;
type CommitmentScope = { target: string; bytes: number; control: ResourceLeaseControl; check: () => void; active: boolean; directory:string;containerUuid:string;id:string;bound:boolean;uncertain:boolean };
const commitments = new WeakMap<DarwinHostCommitmentV1, CommitmentScope>();

async function accountDirectory(control:ResourceLeaseControl,existingOnly=false): Promise<string> {
 const account = userInfo(), uid = process.getuid?.();
 if (uid === undefined || account.uid !== uid || !isAbsolute(account.homedir)) throw Error("Actual Darwin account home required");
 const home = realpathSync(account.homedir), owner = lstatSync(home, { bigint: true });
 if (!owner.isDirectory() || owner.isSymbolicLink() || owner.uid !== BigInt(uid) || (owner.mode & 0o022n) !== 0n) throw Error("Account-owned non-writable physical home required");
 const directory = join(home, protocol.accountDirectory);
 if (directory.length + protocol.accountPathReserveUnits > protocol.maximumPathUnits) throw Error("Bounded account commitment path required");
 if (!existingOnly) try { mkdirSync(directory, { mode: 0o700 }); } catch (error) { if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error; }
 const row = lstatSync(directory, { bigint: true });
 if (realpathSync(directory) !== directory || !row.isDirectory() || row.isSymbolicLink() || row.uid !== BigInt(uid) || (row.mode & 0o7777n) !== 0o700n) throw Error("Canonical private account commitment directory required");
 if(!existingOnly){await syncNativeDirectoryMetadataV1(home,home,control);const current=lstatSync(directory,{bigint:true}),homeAfter=lstatSync(home,{bigint:true});if(current.dev!==row.dev||current.ino!==row.ino||current.uid!==BigInt(uid)||(current.mode&0o7777n)!==0o700n||homeAfter.dev!==owner.dev||homeAfter.ino!==owner.ino||homeAfter.uid!==BigInt(uid)||(homeAfter.mode&0o022n)!==0n)throw Error("Original account commitment directory changed during durability");}
 return directory;
}
function targetDigest(target: string): string { return createHash("sha256").update(protocol.hashDomain).update("\0").update(target).digest("hex"); }
function sampleCapacity(path: string, containerUuid: string, minimumFreeBytes: number): Readonly<{ containerUuid: string; volumeBytes: number; availableBytes: number; minimumFreeBytes: number }> {
 const fs = statfsSync(path, { bigint: true }), total = fs.blocks * fs.bsize, free = fs.bavail * fs.bsize;
 if (total <= 0n || free < 0n || free > total || total > BigInt(Number.MAX_SAFE_INTEGER) || free > BigInt(Number.MAX_SAFE_INTEGER)) throw Error("Finite physical APFS capacity sample required");
 return Object.freeze({ containerUuid, volumeBytes: Number(total), availableBytes: Number(free), minimumFreeBytes });
}
/** 🔒️ Requires the original active proof for the exact physical target and amount. */
export function requireDarwinHostCommitmentV1(proof: DarwinHostCommitmentV1, target: string, bytes: number, control: ResourceLeaseControl): void {
 const scope = commitments.get(proof);
 if (!scope?.active || scope.uncertain || scope.target !== target || scope.bytes !== bytes) throw Error("Original scoped Darwin host commitment required");
 requireIssuedResourceControlRefinementV1(scope.control, control);checkResourceLeaseControl(control);scope.check();
}
/** 🔁️ Keeps the original charge when the exact still-unbound target is retried under exclusive target custody. */
export function retryDarwinHostCommitmentV1(state:HostCommitmentStateV1,targetDigest:string,bytes:number):string|undefined{
 const previous=state.rows.find(row=>row.target===targetDigest);
 if(!previous)return undefined;
 if(previous.bytes!==bytes||previous.backing!==null)throw Error("Original unbound host commitment required for retry");
 return previous.id;
}
/** 🏦️ Reserves an exact direct-child target in the account's durable per-container journal, after releasing the unbound reservations whose holder is gone (`reapAbandonedHostCommitmentsV1`); a target that already exists is a leftover of a dead birth (the birth holds the target resource for its whole body, and this call holds it now), which `leftover` retires before the fresh-target requirement is judged; a leftover that stays is refused as `HostCommitmentTargetRefusedV1`, naming the path and why (for a held one the holders and the wait), and the reservation row a retired bound leftover left behind is released with it.
 * @see ./🚧️refusal.ts */
export async function withDarwinHostCommitmentV1<T>(input: Readonly<{ targetAncestor: string; target: string; bytes: number; minimumFreeBytes: number; control: ResourceLeaseControl; leftover: (target: string) => Promise<HostCommitmentLeftoverV1 | HostCommitmentHeldV1> }>, body: (proof: DarwinHostCommitmentV1, control: ResourceLeaseControl) => Promise<T>): Promise<T> {
 const { targetAncestor, target, bytes, minimumFreeBytes, control } = input;
 if (process.platform !== "darwin" || !isAbsolute(targetAncestor) || resolve(targetAncestor) !== targetAncestor || !isAbsolute(target) || resolve(target) !== target || dirname(target) !== targetAncestor || !basename(target) || target.length > protocol.maximumPathUnits || !Number.isSafeInteger(bytes) || bytes <= 0 || !Number.isSafeInteger(minimumFreeBytes) || minimumFreeBytes < 0 || typeof body !== "function") throw Error("Exact bounded Darwin host commitment request required");
 requireIssuedResourceControlV1(control);checkResourceLeaseControl(control);
 const directory = await accountDirectory(control);
 return withArtifactDescriptorV1(() => open(targetAncestor, constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW), async handle => {
  const original = fstatSync(handle.fd, { bigint: true });
  const check = () => {
   checkResourceLeaseControl(control);
   const held = fstatSync(handle.fd, { bigint: true }), current = lstatSync(targetAncestor, { bigint: true });
   const uid = process.getuid?.();
   if (uid === undefined || !held.isDirectory() || !current.isDirectory() || current.isSymbolicLink() || realpathSync(targetAncestor) !== targetAncestor || held.dev !== original.dev || held.ino !== original.ino || current.dev !== original.dev || current.ino !== original.ino || held.uid !== BigInt(uid) || current.uid !== BigInt(uid) || (held.mode & 0o7777n) !== 0o700n || (current.mode & 0o7777n) !== 0o700n) throw Error("Original private physical host commitment ancestor changed");
  };
  check();
  const containerUuid=(await readDarwinHostContainerIdentityV1(targetAncestor,control)).toLowerCase(),resource=hostCommitmentLedgerResourceV1(containerUuid),digest=targetDigest(target);
  const targetResource=resource+":target:"+digest,targetBinding={directory,resource:targetResource,path:resourceLeasePathV1(directory,targetResource)};
  const targetLease=await acquireQueuedResourceLease({directory,resource:targetResource,mode:"exclusive",owner:randomBytes(16).toString("hex"),signal:control.signal,control});
  try{
   const targetWriter=captureResourceLeaseWriterProofV1(targetLease,directory,targetResource,control);
   const checkTarget=()=>{check();requireResourceLeaseWriterProofV1(targetWriter,targetBinding,control);};
   let verdict:HostCommitmentLeftoverV1="kept",held:HostCommitmentHeldV1|undefined;
   const requireAbsent=()=>{checkTarget();if(lstatSync(target,{throwIfNoEntry:false})!==undefined)throw new HostCommitmentTargetRefusedV1(target,verdict==="retired"?"kept":verdict,held);};
   if(lstatSync(target,{throwIfNoEntry:false})!==undefined){checkTarget();const outcome=await input.leftover(target);if(typeof outcome==="string")verdict=outcome;else{verdict="held";held=outcome;}}
   requireAbsent();
   const lease=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),signal:control.signal,control});
   let id:string;
   try{
    if((await readDarwinHostContainerIdentityV1(targetAncestor,control)).toLowerCase()!==containerUuid)throw Error("Original APFS host container changed before reservation");
    requireAbsent();
    const writer=captureResourceLeaseWriterProofV1(lease,directory,resource,control);
    const current=await reapAbandonedHostCommitmentsV1({directory,containerUuid,writer,control,state:readHostCommitmentJournalV1({directory,containerUuid,writer,control}),own:{target:digest,bytes,absent:true}});
    const previous=retryDarwinHostCommitmentV1(current,digest,bytes);
    const measure=()=>{requireAbsent();return sampleCapacity(targetAncestor,containerUuid,minimumFreeBytes);};
    if(previous){
     requireHostCommitmentRoomV1({...current,heldBytes:current.heldBytes-hostCommitmentChargeBytesV1(bytes)},measure(),hostCommitmentChargeBytesV1(bytes));
     id=previous;
    }else{
     id=randomBytes(32).toString("hex");
     appendHostCommitmentJournalV1({directory,containerUuid,writer,control,event:{type:"reserved",id,target:digest,bytes},measure});
    }
    checkTarget();
   }finally{lease.release();}
   const proof=Object.freeze({}) as DarwinHostCommitmentV1,scope:CommitmentScope={target,bytes,control,check:checkTarget,active:true,directory,containerUuid,id,bound:false,uncertain:false};
   commitments.set(proof,scope);
   try{requireAbsent();return await body(proof,control);}finally{scope.active=false;}
  }finally{targetLease.release();}
 });
}

/** 🔗️ Binds or revalidates the original reservation against a genuinely mounted image. */
export async function bindDarwinHostCommitmentV1(proof:DarwinHostCommitmentV1,image:import("../../🌐️platform/📋️contract/🟦️.ts").NativeImageStorageV1,input:import("../../🔌️port/🟦️.ts").NativeFixedPlatformOptionsV1):Promise<void>{
 const scope=commitments.get(proof),control=input.control;
 if(!scope)throw Error("Original Darwin commitment required");
 requireDarwinHostCommitmentV1(proof,input.directory,input.maximumPhysicalBytes,control);
 const binding=await import("./🔗️binding/🟦️.ts");
 try{
  await binding.withDarwinMountedHostBackingV1(image,input,async(evidence,actual)=>{
   requireDarwinHostCommitmentV1(proof,input.directory,input.maximumPhysicalBytes,actual);
   if(evidence.containerUuid!==scope.containerUuid)throw Error("Original committed APFS container required");
   const resource=hostCommitmentLedgerResourceV1(scope.containerUuid),lease=await acquireQueuedResourceLease({directory:scope.directory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),signal:actual.signal,control:actual});
   try{
    requireDarwinHostCommitmentV1(proof,input.directory,input.maximumPhysicalBytes,actual);
    const writer=captureResourceLeaseWriterProofV1(lease,scope.directory,resource,actual),state=readHostCommitmentJournalV1({directory:scope.directory,containerUuid:scope.containerUuid,writer,control:actual}),matches=state.rows.filter(row=>row.id===scope.id&&row.target===targetDigest(scope.target)&&row.bytes===scope.bytes);
    if(matches.length!==1)throw Error("Exact original host reservation required");
    if(matches[0]!.backing===null&&!scope.bound)appendHostCommitmentJournalV1({directory:scope.directory,containerUuid:scope.containerUuid,writer,control:actual,event:{type:"bound",id:scope.id,backing:evidence.backing}});
    else if(!scope.bound||matches[0]!.backing!==evidence.backing)throw Error("Exact original bound host backing required");
    requireDarwinHostCommitmentV1(proof,input.directory,input.maximumPhysicalBytes,actual);scope.bound=true;
   }finally{lease.release();}
  });
 }catch(error){scope.uncertain=true;throw error;}
}

/** 📏️ Reads actual host space and same-account outstanding charges under this exact live commitment. */
export async function observeDarwinHostCommitmentCapacityV1(proof:DarwinHostCommitmentV1,minimumFreeBytes:number,control:ResourceLeaseControl):Promise<Readonly<{containerUuid:string;volumeBytes:number;availableBytes:number;minimumFreeBytes:number;floorBytes:number;heldBytes:number}>>{
 const scope=commitments.get(proof);
 if(!scope||!Number.isSafeInteger(minimumFreeBytes)||minimumFreeBytes<0)throw Error("Exact scoped host capacity observation required");
 requireDarwinHostCommitmentV1(proof,scope.target,scope.bytes,control);
 const resource=hostCommitmentLedgerResourceV1(scope.containerUuid),lease=await acquireQueuedResourceLease({directory:scope.directory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),signal:control.signal,control});
 try{
  requireDarwinHostCommitmentV1(proof,scope.target,scope.bytes,control);
  if((await readDarwinHostContainerIdentityV1(dirname(scope.target),control)).toLowerCase()!==scope.containerUuid)throw Error("Original APFS host container changed");
  const writer=captureResourceLeaseWriterProofV1(lease,scope.directory,resource,control),state=readHostCommitmentJournalV1({directory:scope.directory,containerUuid:scope.containerUuid,writer,control}),matches=state.rows.filter(row=>row.id===scope.id&&row.target===targetDigest(scope.target)&&row.bytes===scope.bytes);
  if(matches.length!==1)throw Error("Exact original host reservation required");
  const capacity=sampleCapacity(dirname(scope.target),scope.containerUuid,minimumFreeBytes);
  requireDarwinHostCommitmentV1(proof,scope.target,scope.bytes,control);return Object.freeze({...capacity,floorBytes:Math.max(minimumFreeBytes,nativeImageCommitmentReserveBytesV1(capacity.volumeBytes)),heldBytes:state.heldBytes});
 }finally{lease.release();}
}

/** ♻️ Reissues a bound commitment only while its exact existing mounted receiver remains borrowed. */
export async function withRecoveredDarwinHostCommitmentV1<T>(input:Readonly<{targetAncestor:string;options:import("../../🔌️port/🟦️.ts").NativeFixedPlatformOptionsV1}>,body:(proof:DarwinHostCommitmentV1,control:ResourceLeaseControl,read:import("../../🌐️platform/🟦️.ts").NativeExistingImageReadV1)=>Promise<T>):Promise<T>{
 const {targetAncestor,options}=input,{directory:target,maximumPhysicalBytes:bytes,control}=options;
 if(process.platform!=="darwin"||!isAbsolute(targetAncestor)||resolve(targetAncestor)!==targetAncestor||!isAbsolute(target)||resolve(target)!==target||dirname(target)!==targetAncestor||target.length>protocol.maximumPathUnits||!Number.isSafeInteger(bytes)||bytes<=0||typeof body!=="function")throw Error("Exact recovered Darwin host commitment request required");
 requireIssuedResourceControlV1(control);checkResourceLeaseControl(control);
 const directory=await accountDirectory(control,true),binding=await import("./🔗️binding/🟦️.ts");
 return withArtifactDescriptorV1(()=>open(targetAncestor,constants.O_RDONLY|constants.O_DIRECTORY|constants.O_NOFOLLOW),async handle=>{
  const original=fstatSync(handle.fd,{bigint:true});
  const checkAncestor=()=>{checkResourceLeaseControl(control);const held=fstatSync(handle.fd,{bigint:true}),current=lstatSync(targetAncestor,{bigint:true}),uid=process.getuid?.();if(uid===undefined||!held.isDirectory()||!current.isDirectory()||current.isSymbolicLink()||realpathSync(targetAncestor)!==targetAncestor||held.dev!==original.dev||held.ino!==original.ino||current.dev!==original.dev||current.ino!==original.ino||held.uid!==BigInt(uid)||current.uid!==BigInt(uid)||(held.mode&0o7777n)!==0o700n||(current.mode&0o7777n)!==0o700n)throw Error("Original recovered host commitment ancestor changed");};
  checkAncestor();
  return binding.withDarwinExistingMountedHostBackingV1(options,async(evidence,actual,requireLive,read)=>{
   checkAncestor();requireLive();const containerUuid=evidence.containerUuid,resource=hostCommitmentLedgerResourceV1(containerUuid),lease=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),signal:actual.signal,control:actual});
   let id="";
   try{
    checkAncestor();requireLive();if((await readDarwinHostContainerIdentityV1(targetAncestor,actual)).toLowerCase()!==containerUuid)throw Error("Original recovered APFS container changed");
    const writer=captureResourceLeaseWriterProofV1(lease,directory,resource,actual),state=readHostCommitmentJournalV1({directory,containerUuid,writer,control:actual}),matches=state.rows.filter(row=>row.target===targetDigest(target)&&row.bytes===bytes&&(row.backing===evidence.backing||row.backing===null));
    if(matches.length!==1)throw Error("Exact original bound host reservation required");id=matches[0]!.id;
    if(matches[0]!.backing===null)appendHostCommitmentJournalV1({directory,containerUuid,writer,control:actual,event:{type:"bound",id,backing:evidence.backing}});checkAncestor();requireLive();
   }finally{lease.release();}
   const check=()=>{checkAncestor();requireLive();},proof=Object.freeze({}) as DarwinHostCommitmentV1,scope:CommitmentScope={target,bytes,control:actual,check,active:true,directory,containerUuid,id,bound:true,uncertain:false};
   commitments.set(proof,scope);
   try{check();return await body(proof,actual,read);}finally{scope.active=false;}
  });
 });
}
