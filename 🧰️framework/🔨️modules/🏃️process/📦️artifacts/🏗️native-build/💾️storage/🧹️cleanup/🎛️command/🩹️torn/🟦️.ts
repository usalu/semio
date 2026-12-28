import{createHash}from"node:crypto";
import{existsSync,lstatSync,readdirSync,readFileSync,renameSync,rmSync}from"node:fs";
import{basename,dirname,join}from"node:path";
import{sayNativeBuildV1}from"../../../../📖️texts/🟦️.ts";
import{guardedPartitionMoveV1,partitionNameTakenV1,refusePartitionMoveV1,systemPartitionMovePortsV1,partitionHoldsNoLooseFilesV1,PARTITION_ORIGIN_FORM_V1,type PartitionMovePortsV1}from"../../../../../../🔒️leases/🚚️moves/🟦️.ts";
import{nativeStorageBackendsV1}from"../../../🔌️backends/🧭️selection/🟦️.ts";
import{requireNativeStorageRootCapabilityV1}from"../../../🛂️root-capability/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const policy=schema.definitions.Policy.const;
/** 🩹️ What one receiver directory physically holds, as a closed input of the verdict so any language implements the same decision: the state of its receipt and backing, a backing of another backend, a live kernel or mount association, and whether the caller holds the exclusive image lease. */
export type NativeTornReceiverFactsV1=Readonly<{receipt:"valid"|"absent"|"invalid";backing:"file"|"absent"|"other";alternate:boolean;attached:boolean;mounted:boolean;exclusive:boolean}>;
/** ⚖️ `intact` leaves the receiver to the strict opener, `defer` waits for the exclusive writer, `retire` moves the unowned torn receiver aside and drops it, `refuse` keeps the strict refusal because something may still own it. */
export type NativeTornReceiverVerdictV1="intact"|"defer"|"retire"|"refuse";

/** ⚖️ Decides a receiver whose receipt and backing do not form a pair: a complete pair and a receiver holding neither are intact; a torn one is retired only when it is provably unowned (nothing attached, nothing mounted, no backing of another backend) and the exclusive lease is held.
 * @see ./🧪️tests/🟦️.ts */
export function decideNativeTornReceiverV1(facts:NativeTornReceiverFactsV1):NativeTornReceiverVerdictV1{
 if(facts.receipt==="valid"&&facts.backing==="file")return"intact";
 if(facts.alternate||facts.attached||facts.mounted||facts.backing==="other")return"refuse";
 if(facts.receipt==="absent"&&facts.backing==="absent")return"intact";
 return facts.exclusive?"retire":"defer";
}

/** 🫳️ Whether an attachment may be released so that a torn receiver can be born anew: the caller holds the exclusive image lease, so no creator of the protocol can be using it, and its backing was never published (mounted or not) or its receipt is broken and nothing is mounted from it.
 * @see ./🧪️tests/🫳️release.json */
export function releasesNativeTornAttachmentV1(facts:NativeTornReceiverFactsV1):boolean{return facts.backing==="file"&&facts.attached&&!facts.alternate&&facts.exclusive&&(facts.receipt==="absent"||facts.receipt==="invalid"&&!facts.mounted);}

/** 🚑️ What the next start does with a receiver a creation left behind: releases such an attachment (`release` detaches politely, never forced) and decides on what is then observed. */
export async function healNativeTornReceiverV1(observe:()=>NativeTornReceiverFactsV1,release:()=>Promise<unknown>):Promise<NativeTornReceiverVerdictV1>{
 let facts=observe();if(releasesNativeTornAttachmentV1(facts)){await release();facts=observe();}
 return decideNativeTornReceiverV1(facts);
}

const kind=(path:string)=>{const row=lstatSync(path,{throwIfNoEntry:false});return row===undefined?"absent":row.isSymbolicLink()?"other":row.isFile()?"file":"other";};
/** 🔎️ Reads the facts of one receiver without following links; `validate` judges the authored receipt against the current schema, `attached` answers whether the kernel or the partition still associates the backing, and a throwing `attached` counts as attached because ownership is then not provable. */
export function observeNativeTornReceiverV1(input:Readonly<{directory:string;image:string;receipt:string;root:string;exclusive:boolean;validate:(authored:unknown)=>boolean;attached:(image:string,root:string)=>boolean}>):NativeTornReceiverFactsV1{
 const backing=kind(input.image),receiptKind=kind(input.receipt);let receipt:"valid"|"absent"|"invalid"=receiptKind==="absent"?"absent":"invalid";
 if(receiptKind==="file"&&lstatSync(input.receipt).size<=policy.maximumReceiptBytes)try{receipt=input.validate(JSON.parse(readFileSync(input.receipt,"utf8")))?"valid":"invalid";}catch{receipt="invalid";}
 const rootRow=lstatSync(input.root,{throwIfNoEntry:false}),mounted=rootRow!==undefined&&rootRow.dev!==lstatSync(input.directory).dev;
 let attached=false;try{attached=input.attached(input.image,input.root);}catch{attached=true;}
 const alternate=nativeStorageBackendsV1.some(row=>row.backingFilename!==basename(input.image)&&kind(join(input.directory,row.backingFilename))!=="absent");
 return Object.freeze({receipt,backing,alternate,attached,mounted,exclusive:input.exclusive});
}

const plain=(path:string):boolean=>{for(const name of readdirSync(path)){const child=join(path,name),row=lstatSync(child);if(row.isDirectory()){if(!plain(child))return false;}else if(!row.isFile())return false;}return true;};
/** 🪹️ Whether a receiver is an empty envelope: only declared members, so no backing image, and nothing in its root or its volume. */
const emptyEnvelope=(directory:string,root:string):boolean=>readdirSync(directory).every(name=>(policy.envelopeMembers as readonly string[]).includes(name))&&[basename(root),policy.volume].every(folder=>{try{return readdirSync(join(directory,folder)).length===0;}catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT";}});
/** 🧹️ Moves one torn receiver atomically beside itself so its path is free for a fresh creation, only while the shared check says that nobody but `own` (the lease the caller holds, with whoever waits for it) works in it, asked before the move and again after it; else nothing is moved or deleted and the refusal says who is in the way. The moved tree is dropped only when it is an empty envelope of plain directories on the device of the receiver; anything else stays under its `torn-` name, (this function does not delete it; the mesh collector may, when space is short and nothing inside was written for an hour). Returns the retained path and whether it was dropped.
 * @see ./🧪️tests/🛡️guard.json
 * @see ../../../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs */
export function retireNativeTornReceiverV1(directory:string,root:string,own?:string,ports:PartitionMovePortsV1=systemPartitionMovePortsV1()):Readonly<{retained:string;removed:boolean}>{
 requireNativeStorageRootCapabilityV1(directory,policy.operation);
 const row=lstatSync(directory,{bigint:true});if(!row.isDirectory()||row.isSymbolicLink())throw Error("Torn Native receiver directory required: "+directory);
 const retained=join(dirname(directory),policy.retainedPrefix+createHash("sha256").update(directory+"\0"+row.dev+":"+row.ino).digest("hex").slice(0,policy.identityDigestCharacters));
 if(retained.length>policy.maximumPathCharacters||existsSync(retained))throw Error("Free retained torn Native receiver destination required: "+retained);
 const empty=emptyEnvelope(directory,root),answer=guardedPartitionMoveV1({from:directory,to:retained,own,origin:{step:"retireNativeTornReceiverV1",cause:"torn-receiver"},noLooseFiles:partitionHoldsNoLooseFilesV1(directory),move:()=>renameSync(directory,retained),back:()=>renameSync(retained,directory),taken:()=>[directory].filter(partitionNameTakenV1)},ports);
 if(!answer.moved)throw refusePartitionMoveV1(answer);
 const inside=join(retained,basename(root)),host=lstatSync(retained),underlying=lstatSync(inside,{throwIfNoEntry:false}),removable=empty&&emptyEnvelope(retained,root)&&(underlying===undefined||underlying.dev===host.dev)&&plain(retained);
 if(removable){rmSync(retained,{recursive:true,force:true});rmSync(retained+PARTITION_ORIGIN_FORM_V1.suffix,{force:true});}
 if(removable)sayNativeBuildV1("storage.torn-native-receiver-was-unowned-and-dropped-it-is-born-anew",{directory},"warn");
 else sayNativeBuildV1("storage.torn-native-receiver-was-unowned-and-retained-it-is-born-anew",{directory,retained},"warn");
 return Object.freeze({retained,removed:removable});
}
