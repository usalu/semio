import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {NATIVE_IMAGE_COMMITMENT_V1,nativeImageCommitmentRequestCostBytesV1,nativeImageCommitmentReserveBytesV1} from "../🟦️.ts";

export type HostCommitmentEventV1=
 |Readonly<{type:"reserved";id:string;target:string;bytes:number}>
 |Readonly<{type:"bound";id:string;backing:string}>
 |Readonly<{type:"released";id:string;backing:string|null}>;
type HostCommitmentRowV1=Readonly<{id:string;target:string;bytes:number;backing:string|null}>;
export type HostCommitmentJournalV1=Readonly<{version:1;containerUuid:string;events:readonly HostCommitmentEventV1[]}>;
export type HostCommitmentStateV1=Readonly<{containerUuid:string;heldBytes:number;rows:readonly HostCommitmentRowV1[]}>;

/** 🪙️ What a reserved target charges its APFS container: the growth reserve every sparse image promises at its birth, never more than it declares (`nativeImageCommitmentRequestCostBytesV1`), so a 96 GiB declaration that holds almost nothing does not claim 96 GiB of a 256 GB disk. Pure and language-agnostic. */
export function hostCommitmentChargeBytesV1(declaredBytes:number):number{return nativeImageCommitmentRequestCostBytesV1(declaredBytes);}

/** 🧾️ Projects a bounded APFS commitment journal; unfinished (unbound) reservations retain their charge (`hostCommitmentChargeBytesV1`) across process lifetimes; a bound image no longer charges, because the blocks it holds already reduce the measured free space and its growth stays above the floor, so standing images never accumulate a permanent charge that starves every later birth. */
export function projectHostCommitmentJournalV1(value:unknown,containerUuid:string):HostCommitmentStateV1{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed APFS commitment journal required");
 const journal=value as HostCommitmentJournalV1;
 if(journal.containerUuid!==containerUuid||containerUuid==="00000000-0000-0000-0000-000000000000")throw Error("Exact APFS commitment container required");
 const rows=new Map<string,HostCommitmentRowV1>(),usedIds=new Set<string>(),targets=new Set<string>(),backings=new Set<string>();
 for(const event of journal.events){
  if(event.type==="reserved"){
   if(usedIds.has(event.id)||targets.has(event.target)||!Number.isSafeInteger(hostCommitmentChargeBytesV1(event.bytes)))throw Error("Distinct finite host commitment required");
   usedIds.add(event.id);targets.add(event.target);
   rows.set(event.id,Object.freeze({id:event.id,target:event.target,bytes:event.bytes,backing:null}));continue;
  }
  const row=rows.get(event.id);
  if(!row)throw Error("Original host commitment required");
  if(event.type==="bound"){
   if(row.backing!==null||backings.has(event.backing))throw Error("Distinct original backing identity required");
   backings.add(event.backing);rows.set(row.id,Object.freeze({...row,backing:event.backing}));continue;
  }
  if(row.backing!==event.backing)throw Error("Exact retired backing identity required");
  rows.delete(row.id);targets.delete(row.target);if(row.backing!==null)backings.delete(row.backing);
 }
 const held=[...rows.values()].reduce((sum,row)=>sum+(row.backing===null?hostCommitmentChargeBytesV1(row.bytes):0),0);
 if(!Number.isSafeInteger(held))throw Error("Distinct finite host commitment required");
 return Object.freeze({containerUuid,heldBytes:held,rows:Object.freeze([...rows.values()])});
}

export type HostCommitmentCapacityV1=Readonly<{containerUuid:string;volumeBytes:number;availableBytes:number;minimumFreeBytes:number}>;

export type HostCommitmentRoomDetailsV1=Readonly<{version:1;reason:"insufficient-free-after-floor"|"held-commitments";availableBytes:number;floorBytes:number;heldBytes:number;requestedBytes:number;shortfallBytes:string}>;

/** 📏️ A bounded refusal names only measured capacity and existing promises, never host paths. */
export class HostCommitmentRoomErrorV1 extends Error{
 readonly details:HostCommitmentRoomDetailsV1;
 constructor(details:HostCommitmentRoomDetailsV1){super("APFS host commitment would exceed free space above its reserve: "+JSON.stringify(details));this.name="HostCommitmentRoomError";this.details=Object.freeze({...details});}
}

/** 🪶️ The room a request must find above the floor: its growth reserve shrunk to at most one alignment unit, because a sparse image holds nothing at its birth and its growth stays governed by the floor; a host with less room than that is refused instead of being asked for the whole reserve. Pure and language-agnostic. */
export function hostCommitmentNeededBytesV1(requestBytes:number):number{return Math.min(requestBytes,NATIVE_IMAGE_COMMITMENT_V1.alignBytes);}

/** 📏️ Charges the shrunk request (`hostCommitmentNeededBytesV1`) and each outstanding unbound promise against the measured container free space above its floor. */
export function requireHostCommitmentRoomV1(state:HostCommitmentStateV1,sample:HostCommitmentCapacityV1,requestBytes:number):void{
 const {containerUuid,volumeBytes,availableBytes,minimumFreeBytes}=sample;
 if(containerUuid!==state.containerUuid||![volumeBytes,availableBytes,minimumFreeBytes,requestBytes].every(Number.isSafeInteger)||volumeBytes<=0||availableBytes<0||availableBytes>volumeBytes||minimumFreeBytes<0||requestBytes<=0)throw Error("Exact bounded APFS host capacity sample required");
 const floor=Math.max(minimumFreeBytes,nativeImageCommitmentReserveBytesV1(volumeBytes)),needed=hostCommitmentNeededBytesV1(requestBytes);
 if(needed>availableBytes-floor-state.heldBytes){
  if(!Number.isSafeInteger(state.heldBytes)||state.heldBytes<0||!Number.isSafeInteger(floor))throw Error("APFS host commitment would exceed free space above its reserve");
  const shortfall=BigInt(needed)+BigInt(floor)+BigInt(state.heldBytes)-BigInt(availableBytes);
  throw new HostCommitmentRoomErrorV1({version:1,reason:needed>availableBytes-floor?"insufficient-free-after-floor":"held-commitments",availableBytes,floorBytes:floor,heldBytes:state.heldBytes,requestedBytes:requestBytes,shortfallBytes:shortfall.toString()});
 }
}
