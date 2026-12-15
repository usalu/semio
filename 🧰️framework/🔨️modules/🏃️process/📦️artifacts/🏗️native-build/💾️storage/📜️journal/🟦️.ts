import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";
import{dirname,posix}from"node:path";
import{nativeStorageSiblingHashV1}from"../📍️sibling/🟦️.ts";
import{applyNativeStorageFundingEventV1,requireNativeStorageFundingStateV1}from"../💰️funding/🔁️replacement/📋️model/🟦️.ts";
import{types}from"node:util";
import{compileJsonSchemaSubset,validateJsonSchemaSubset}from"../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import declaredSchema from"../🧬️schema/🔣️.json" with{type:"json"};
type Immutable<T>=T extends object?{readonly[K in keyof T]:Immutable<T[K]>}:T;
function freeze<T>(value:T):Immutable<T>{if(value&&typeof value==="object"){for(const child of Object.values(value))freeze(child);Object.freeze(value);}return value as Immutable<T>;}
/** 🔐️ Owns the single immutable loaded contract shared by journal DATA and Native orchestration. */
export const nativeStorageSchemaV1=freeze(structuredClone(declaredSchema));
const schema=nativeStorageSchemaV1;
/** 👓️ Admits closed schema DATA without allocating storage or granting Native custody. */
export function readNativeStorageDataV1<T>(definition:keyof typeof schema.definitions,value:unknown):T{const errors=validateJsonSchemaSubset(schema.definitions[definition],value,schema);if(errors.length)throw Error(`Invalid native storage ${definition}: ${errors.join("; ")}`);return value as T;}

const admit=readNativeStorageDataV1;
/** 💾️ Describes one fixed managed allocation envelope; its lease directory fixes the sole queue catalog. */
export type NativeStoragePolicyV1=Readonly<{version:1;root:string;leaseDirectory:string;capacityBytes:number;maximumWorkspaceBytes:number;maximumArtifactBytes:number;maximumPersistentBytes?:number}>;

/** 🧮️ Retains conservative charge through publication, cancellation and physical retirement. */
/** ⚖️ Requires the persistent-state charges and every other charge to stay within their own disjoint budgets: the artifact budget fits beside the persistent budget inside the workspace, the persistent charges (held plus `request`) fit the persistent budget and all other charges fit the artifact budget. A policy without a persistent budget has none to guard. */
export function requireNativeStorageDisjointQuotaV1(policy:Readonly<Pick<NativeStoragePolicyV1,"maximumWorkspaceBytes"|"maximumArtifactBytes"|"maximumPersistentBytes">>,held:readonly Readonly<{kind:string;bytes:number}>[],request?:Readonly<{kind:string;bytes:number}>):void{
 const persistentBudget=policy.maximumPersistentBytes;if(persistentBudget===undefined)return;
 let persistent=0,other=0;for(const row of request===undefined?held:[...held,request]){if(row.kind==="persistent-state")persistent+=row.bytes;else other+=row.bytes;}
 if(policy.maximumArtifactBytes>policy.maximumWorkspaceBytes-persistentBudget||persistent>persistentBudget||other>policy.maximumArtifactBytes)throw Error("Native storage charges exceed their disjoint persistent and artifact budgets");
}
export type NativeStorageFundingPredecessorV1=Readonly<{id:string;owner:string;kind:"artifact-publication";bytes:number;phase:"committed"}>;
/** 🧾️ Retains the old commitment while a separately issued delta is pending or records its atomic settlement. */
export type NativeStorageFundingAssociationV1=Readonly<{version:1;phase:"reserved"|"settled";predecessor:NativeStorageFundingPredecessorV1;targetBytes:number;contextSha256:string}>;
/** 💰️ Counts actual committed funding and a distinct reserved replacement delta without an uncharged gap. */
export type NativeStorageAllocationV1=Readonly<{funding?:NativeStorageFundingAssociationV1;child?:NativeStorageChildRequestV1;id:string;owner:string;kind:"compiler-workspace"|"compiler-state"|"persistent-state"|"artifact-publication"|"artifact-restore";bytes:number;phase:"reserved"|"committed"|"retiring"}>;

/** 🌱️ Records the exact closed child request funded by this parent allocation; DATA alone issues no child. */
export type NativeStorageChildRequestV1=Readonly<{version:1;allocation:string;parentIdentity:string;directory:string;filesystemBytes:number;maximumPhysicalBytes:number;policySha256:string}>;

/** 🧱️ Captures only the four immutable child declaration fields before any parent or allocator effect. */
export type NativeStorageChildDeclarationV1=Pick<NativeStorageChildRequestV1,"directory"|"filesystemBytes"|"maximumPhysicalBytes"|"policySha256">;

/** 📚️ Projects the durable storage event stream without expiring unfinished owners. */
export type NativeStorageStateV1=Readonly<{version:1;sequence:number;allocations:readonly NativeStorageAllocationV1[]}>;

/** 🪞️ Copies validated ordinary journal DATA into detached immutable rows without granting Native custody. */
export function snapshotNativeStorageStateV1(state:NativeStorageStateV1):NativeStorageStateV1{return Object.freeze({...state,allocations:Object.freeze(state.allocations.map(row=>Object.freeze({...row,...(row.funding?{funding:Object.freeze({...row.funding,predecessor:Object.freeze({...row.funding.predecessor})})}:{}),...(row.child?{child:Object.freeze({...row.child})}:{})})))});}

/** 📨️ Records allocation custody changes; retirement follows physical release, never a PID timeout. */
export type NativeStorageFundingEventV1=Readonly<{type:"funding-reserved"|"funding-settled"|"funding-aborted";expectedSequence:number;allocation:NativeStorageAllocationV1}>;
/** 📱️ Applies ordinary events or a separately issued funding replacement. */
export type NativeStorageEventV1=NativeStorageFundingEventV1|Readonly<{type:"reserved";allocation:NativeStorageAllocationV1}>|Readonly<{type:"committed"|"retiring"|"retired";id:string}>|Readonly<{type:"checkpoint";state:NativeStorageStateV1}>|Readonly<{type:"rebudgeted";expectedSequence:number;allocation:NativeStorageAllocationV1;bytes:number}>|Readonly<{type:"regrown";expectedSequence:number;allocation:NativeStorageAllocationV1;bytes:number}>|Readonly<{type:"persistent-state-released";expectedSequence:number;allocation:NativeStorageAllocationV1;destinationSha256:string}>;

/** 📉️ Binds a shrink to the entire current allocation and journal sequence. */
export type NativeStorageRebudgetRequestV1=Readonly<{version:1;expectedSequence:number;allocation:NativeStorageAllocationV1;bytes:number}>;
/** 📈️ The request to grow one committed envelope to a regrown policy. */
export type NativeStorageRegrowRequestV1=NativeStorageRebudgetRequestV1;

/** 🗜️ Identifies a real enforcing backing and its complete bounded host allocation. */
export type NativeStorageBackingV1=Readonly<{identity:string;root:string;maximumPhysicalBytes:number}>;

/** 🧲️ Starts an empty event projection. */
export function nativeStorageStateV1():NativeStorageStateV1{return{version:1,sequence:0,allocations:[]};}

/** ⚖️ Includes reserved, committed and physically retiring allocations equally. */
export function nativeStorageUsedBytesV1(state:NativeStorageStateV1):number{return state.allocations.reduce((sum,row)=>{if(!Number.isSafeInteger(sum+row.bytes))throw Error("Native storage capacity overflow");return sum+row.bytes;},0);}

/** 🛂️ Applies one custody event only when the complete conservative allocation fits. */
export function nativeStorageEventV1(state:NativeStorageStateV1,event:NativeStorageEventV1,capacityBytes:number):NativeStorageStateV1{
 admit("State",state);admit("Event",event);requireNativeStorageFundingStateV1(state.allocations);if(event.type==="reserved"&&event.allocation.funding||(event.type==="rebudgeted"||event.type==="regrown"||event.type==="persistent-state-released")&&(event.allocation.funding||state.allocations.find(row=>row.id===event.allocation.id)?.funding)||event.type==="committed"&&state.allocations.find(row=>row.id===event.id)?.funding)throw Error("Only the native replacement issuer creates funding associations");for(const row of[...state.allocations,...((event.type==="reserved"||event.type==="rebudgeted"||event.type==="regrown"||event.type==="persistent-state-released")?[event.allocation]:event.type==="checkpoint"?event.state.allocations:[])])if(row.child&&(row.kind!=="compiler-state"||row.child.allocation!==row.id||row.child.maximumPhysicalBytes>=row.bytes))throw Error("Exact child funding allocation association required");if(state.allocations.some(row=>row.kind==="persistent-state"&&row.phase==="retiring")||event.type==="checkpoint"&&event.state.allocations.some(row=>row.kind==="persistent-state"&&row.phase==="retiring"))throw Error("Persistent state cannot be retired");if(!Number.isSafeInteger(capacityBytes)||capacityBytes<1)throw Error("Invalid native storage capacity");
 if(event.type==="checkpoint"){if(state.sequence!==0||state.allocations.length)throw Error("Native storage checkpoint must begin the journal");admit("State",event.state);if(nativeStorageUsedBytesV1(event.state)>capacityBytes||new Set(event.state.allocations.map(row=>row.id)).size!==event.state.allocations.length)throw Error("Invalid native storage checkpoint capacity");requireNativeStorageFundingStateV1(event.state.allocations);return event.state;}
 let allocations=[...state.allocations];
 if(nativeStorageUsedBytesV1(state)>capacityBytes||new Set(allocations.map(row=>row.id)).size!==allocations.length)throw Error("Invalid native storage capacity state");
 if(event.type==="funding-reserved"||event.type==="funding-settled"||event.type==="funding-aborted"){
  allocations=[...applyNativeStorageFundingEventV1(state,event,capacityBytes)];
 }else if(event.type==="reserved"){
  if(event.allocation.phase!=="reserved"||allocations.some(row=>row.id===event.allocation.id||!!row.child&&!!event.allocation.child&&row.child.directory===event.allocation.child.directory))throw Error("Native storage reservation identity already held");
  if(event.allocation.bytes>capacityBytes-nativeStorageUsedBytesV1(state))throw Error("Native storage capacity exhausted");allocations.push(event.allocation);
 }else if(event.type==="rebudgeted"){
  const index=allocations.findIndex(row=>row.id===event.allocation.id),allocation=allocations[index];if(!allocation||state.sequence!==event.expectedSequence||allocation.phase!=="committed"||allocation.kind!=="artifact-publication"||event.bytes>=allocation.bytes||(["id","owner","kind","bytes","phase"]as const).some(key=>allocation[key]!==event.allocation[key]))throw Error("Exact committed native rebudget predecessor required");allocations[index]={...allocation,bytes:event.bytes};
 }else if(event.type==="regrown"){
  const index=allocations.findIndex(row=>row.id===event.allocation.id),allocation=allocations[index];if(!allocation||state.sequence!==event.expectedSequence||allocation.phase!=="committed"||allocation.kind!=="artifact-publication"||event.bytes<=allocation.bytes||event.bytes-allocation.bytes>capacityBytes-nativeStorageUsedBytesV1(state)||(["id","owner","kind","bytes","phase"]as const).some(key=>allocation[key]!==event.allocation[key]))throw Error("Exact committed native regrow predecessor within capacity required");allocations[index]={...allocation,bytes:event.bytes};
 }else if(event.type==="persistent-state-released"){
  const index=allocations.findIndex(row=>row.id===event.allocation.id),allocation=allocations[index];if(!allocation||state.sequence!==event.expectedSequence||allocation.kind!=="persistent-state"||allocation.phase!=="committed"||allocation.child||allocation.funding||(["id","owner","kind","bytes","phase"]as const).some(key=>allocation[key]!==event.allocation[key]))throw Error("Exact committed childless persistent State release predecessor required");allocations.splice(index,1);
 }else if(event.type==="committed"||event.type==="retiring"||event.type==="retired"){
  const index=allocations.findIndex(row=>row.id===event.id),allocation=allocations[index];if(!allocation)throw Error("Native storage allocation not held");
  if(allocation.kind==="persistent-state"&&(event.type==="retiring"||event.type==="retired"))throw Error("Persistent state cannot be retired");
  if(event.type==="retired"){if(allocation.phase!=="retiring")throw Error("Native storage physical retirement required");allocations.splice(index,1);}
  else{if(event.type==="committed"&&allocation.phase!=="reserved"||event.type==="retiring"&&allocation.phase==="retiring")throw Error("Invalid native storage custody transition");allocations[index]={...allocation,phase:event.type};}
 }else throw Error("Closed native storage transition required");
 requireNativeStorageFundingStateV1(allocations);if(!Number.isSafeInteger(state.sequence+1))throw Error("Native storage sequence overflow");return{version:1,sequence:state.sequence+1,allocations};
}

/** 🚚️ Moves every child directory of one journal event with `move`; the journal names a directory only relative to the image root, so the bytes of a journal never name the machine that wrote them.
 * @see ./🧬️schema/🔣️.json */
function relocateJournalEvent(event:unknown,move:(directory:string)=>string):unknown{
 if(!event||typeof event!=="object")return event;
 const shifted=(allocation:unknown):unknown=>{const row=allocation as {child?:{directory?:unknown}}|null;return row&&typeof row==="object"&&row.child&&typeof row.child==="object"&&typeof row.child.directory==="string"?{...row,child:{...row.child,directory:move(row.child.directory)}}:allocation;};
 const row=event as {allocation?:unknown;state?:{allocations?:unknown}};
 if("allocation"in row)return{...row,allocation:shifted(row.allocation)};
 if(row.state&&typeof row.state==="object"&&Array.isArray(row.state.allocations))return{...row,state:{...row.state,allocations:row.state.allocations.map(shifted)}};
 return event;
}
const journalSlashes=(path:string)=>path.replaceAll("\\","/");
/** 📍️ The only directory outside the image root a journal names: the funded sibling `<parent directory>-<hash>` of the parent directory that holds the mounted root, written as `../../<parent name>-<hash>`.
 * @see ../📍️sibling/🟦️.ts */
const journalSibling=(base:string,directory:string)=>{const parent=posix.dirname(base),at=posix.dirname(parent);return posix.dirname(directory)===at&&nativeStorageSiblingHashV1(parent,directory)!==undefined?"../../"+posix.basename(directory):undefined;};
/** 🚚️ Writes one journal line (with its newline) of an event whose directories sit under `root` or are its funded sibling: they are written relative to it, so the line is byte-identical at every root.
 * @see ./🧪️tests/🚚️journal-relocation/🟦️.ts */
export function encodeNativeStorageJournalLineV1(event:unknown,root:string):string{
 const base=journalSlashes(root).replace(/\/+$/u,"");
 return JSON.stringify(relocateJournalEvent(event,directory=>{const at=journalSlashes(directory);if(at.startsWith(base+"/"))return at.slice(base.length+1);const sibling=journalSibling(base,at);if(!sibling)throw Error("Native journal directory under the image root or its funded sibling required");return sibling;}))+"\n";
}
/** 🚚️ Reads one journal line (without its newline) and gives its directories back under `root` or as its funded sibling; an absolute or escaping directory is refused, never rebased. */
export function parseNativeStorageJournalLineV1(line:string,root:string):unknown{
 const base=journalSlashes(root).replace(/\/+$/u,"");
 return relocateJournalEvent(JSON.parse(line),directory=>{
  const sibling=directory.startsWith("../../")?posix.join(posix.dirname(posix.dirname(base)),directory.slice(6)):undefined;if(sibling&&journalSibling(base,sibling)===directory)return sibling;
  if(!directory||directory.includes("\\")||directory.startsWith("/")||/^[A-Za-z]:/u.test(directory)||directory.split("/").some(part=>part===".."||part===""||part==="."))throw Error("Relative Native journal directory required");return base+"/"+directory;});
}

const journalProjectionRequestContract=compileJsonSchemaSubset(schema.definitions.JournalProjectionRequest,schema);

/** 💭️ Projects closed journal DATA without storage, allocation or cleanup authority. */
export interface NativeStorageJournalProjectionV1{project(value:unknown,check:()=>void):NativeStorageStateV1}

interface NativeStorageJournalProjectionRequestV1{readonly version:1;readonly text:string;readonly root:string;readonly capacityBytes:number}

function captureJournalProjectionRequest(value:unknown):NativeStorageJournalProjectionRequestV1{
 if(!value||typeof value!=="object"||Array.isArray(value)||types.isProxy(value)||Object.getPrototypeOf(value)!==Object.prototype&&Object.getPrototypeOf(value)!==null)throw Error("Plain journal projection DATA required");const keys=Reflect.ownKeys(value),fields=["version","text","root","capacityBytes"];if(keys.length!==fields.length||keys.some(key=>typeof key!=="string"||!fields.includes(key)))throw Error("Closed journal projection fields required");const captured:Record<string,unknown>={};for(const key of fields){const field=Object.getOwnPropertyDescriptor(value,key);if(!field||!("value"in field)||!field.enumerable)throw Error("Own primitive journal projection fields required");captured[key]=field.value;}if(captured.version!==1||typeof captured.capacityBytes!=="number"||!Number.isSafeInteger(captured.capacityBytes)||captured.capacityBytes<1||typeof captured.text!=="string"||typeof captured.root!=="string"||captured.text.length>schema.definitions.ImageProtocol.const.journalMaximumBytes||journalProjectionRequestContract.validate(captured).length)throw Error("Closed bounded journal projection request required");return Object.freeze(captured)as unknown as NativeStorageJournalProjectionRequestV1;
}

/** 🧠️ Reuses exact immutable event projections only when every historical charge prefix fits. */
export function createNativeStorageJournalProjectionV1():NativeStorageJournalProjectionV1{
 const limits=Object.freeze({...schema.definitions.ImageProtocol.const}),entries=new Map<string,Readonly<{state:NativeStorageStateV1;maximumChargedBytes:number}>>();if(limits.journalMaximumBytes!==schema.definitions.CleanupProtocol.const.journalMaximumBytes||!Number.isSafeInteger(limits.journalProjectionCacheEntries)||limits.journalProjectionCacheEntries<1)throw Error("Aligned finite physical journal projection bound required");const remember=(text:string,entry:Readonly<{state:NativeStorageStateV1;maximumChargedBytes:number}>)=>{entries.delete(text);while(entries.size>=limits.journalProjectionCacheEntries)entries.delete(entries.keys().next().value!);entries.set(text,entry);};return Object.freeze({project(value:unknown,check:()=>void):NativeStorageStateV1{
 const{text,root,capacityBytes}=captureJournalProjectionRequest(value),key=root+"\0"+text;if(typeof check!=="function")throw Error("Synchronous journal check required");check();if(Buffer.byteLength(text)>limits.journalMaximumBytes)throw refuseNativeBuildV1("invalid","storage.bounded-journal-projection-bytes-required");if(text&&!text.endsWith("\n"))throw refuseNativeBuildV1("failed","storage.incomplete-native-cleanup-journal-retained");const previous=entries.get(key);if(previous&&capacityBytes>=previous.maximumChargedBytes){check();remember(key,previous);return previous.state;}
 let state=nativeStorageStateV1(),maximumChargedBytes=0,number=0;for(const line of text?text.slice(0,-1).split("\n"):[]){check();number++;if(!line)throw refuseNativeBuildV1("invalid","storage.unknown-native-cleanup-journal-bytes-retained");try{state=nativeStorageEventV1(state,parseNativeStorageJournalLineV1(line,root)as NativeStorageEventV1,capacityBytes);}catch(error){throw Error(`Native storage journal line ${number} refused: ${(error as Error).message}; line: ${line.slice(0,400)}`,{cause:error});}maximumChargedBytes=Math.max(maximumChargedBytes,nativeStorageUsedBytesV1(state));}const result=snapshotNativeStorageStateV1(state);check();remember(key,Object.freeze({state:result,maximumChargedBytes}));return result;
 }});
}
