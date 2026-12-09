import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
import{closeSync,constants,fsyncSync,lstatSync,openSync,readFileSync,renameSync,rmSync,writeSync}from"node:fs";
import{join}from"node:path";
import{nativeDirectoryAnchorBytesV1,nativeDirectoryLayoutV1,nativeDirectorySystemPortV1,readNativeDirectoryAnchorV1,type NativeDirectoryAnchorV1,type NativeDirectoryLayoutV1}from"../🟦️.ts";
import{nativeDirectorySchemaV1,type NativeDirectoryPlatformPortV1}from"../📋️contract/🟦️.ts";
const growth=nativeDirectorySchemaV1.definitions.Growth.const;
const refuse=(key:keyof typeof growth.refusals):Error=>Error(growth.refusals[key].en+" / "+growth.refusals[key].de);

/** 🌾️ The closed protocol of raising the declared capacity of an existing directory partition: the names of the two staging files, the capacity unit, the progress steps and the bilingual refusals.
 * @see ../🧬️schema/🔣️.json */
export const NATIVE_DIRECTORY_GROW_V1=growth;
/** 🧵️ What recovery of an interrupted growth did: nothing to do, the uncommitted staging files were removed (the old capacity stands), or the receipt of a committed anchor was written (the new capacity stands). */
export type NativeDirectoryGrowRecoveryV1="clean"|"rolled-back"|"completed";
/** 🪢️ The only effects a growth has, as one replaceable seam so a test can fail any of them: create a file exclusively with its bytes made durable, observe a plain file, read a bounded file, replace one name atomically, remove a name, make a directory entry table durable. */
export type NativeDirectoryGrowFilesV1=Readonly<{
 create(path:string,bytes:Uint8Array):void;
 stat(path:string):Readonly<{dev:number;ino:number;size:number}>|undefined;
 read(path:string):Buffer|undefined;
 rename(from:string,to:string):void;
 remove(path:string):void;
 flush(directory:string):void;
}>;
/** 🪡️ What a growth reports while it runs and how it may be cancelled: progress in `progressSteps` steps, an abort signal honored only before the anchor is committed, and the effects seam. */
export type NativeDirectoryGrowHooksV1=Readonly<{signal?:AbortSignal;progress?:(done:number,total:number)=>void;files?:NativeDirectoryGrowFilesV1}>;

/** 🧶️ Builds the effects over the real filesystem: exclusive durable create without following links, a plain-file observation, bounded reads, atomic replacing rename (`rename(2)` on POSIX, `MoveFileExW` with replace-existing through libuv on Windows) and the directory flush of the platform port (`fsync` on POSIX, `FlushFileBuffers` on Windows). */
export function createNativeDirectoryGrowFilesV1(port:NativeDirectoryPlatformPortV1=nativeDirectorySystemPortV1()):NativeDirectoryGrowFilesV1{
 const missing=(error:unknown)=>(error as NodeJS.ErrnoException)?.code==="ENOENT";
 return Object.freeze({
  create:(path,bytes)=>{
   const descriptor=openSync(path,constants.O_WRONLY|constants.O_CREAT|constants.O_EXCL|(constants.O_NOFOLLOW??0),0o600);let failed=false,failure:unknown;
   try{for(let offset=0;offset<bytes.length;){const count=writeSync(descriptor,bytes,offset,bytes.length-offset);if(!count)throw refuseNativeBuildV1("invalid","storage.complete-write-required");offset+=count;}fsyncSync(descriptor);}catch(error){failed=true;failure=error;}
   try{closeSync(descriptor);}catch(error){if(!failed)throw error;}if(failed)throw failure;
  },
  stat:path=>{try{const row=lstatSync(path);if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1)throw refuseNativeBuildV1("invalid","storage.single-plain-file-required",{path:String(path)});return{dev:row.dev,ino:row.ino,size:row.size};}catch(error){if(missing(error))return undefined;throw error;}},
  read:path=>{try{const descriptor=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));try{return readFileSync(descriptor);}finally{closeSync(descriptor);}}catch(error){if(missing(error))return undefined;throw error;}},
  rename:(from,to)=>renameSync(from,to),
  remove:path=>rmSync(path,{force:true}),
  flush:directory=>port.flush(directory)
 });
}

type ReceiptV1=Readonly<Record<string,unknown>&{mountDirectory:unknown;dev:unknown;ino:unknown;size:unknown;filesystemBytes:unknown;maximumPhysicalBytes:unknown}>;
type SeenV1=Readonly<{anchor:NativeDirectoryAnchorV1;file:Readonly<{dev:number;ino:number;size:number}>;receipt:ReceiptV1;state:"current"|"behind"}>;

const observe=(layout:NativeDirectoryLayoutV1,files:NativeDirectoryGrowFilesV1):SeenV1=>{
 const anchorBytes=files.read(layout.anchor),file=files.stat(layout.anchor),receiptBytes=files.read(layout.receipt);
 if(anchorBytes===undefined||file===undefined||receiptBytes===undefined||receiptBytes.length>growth.maximumReceiptBytes)throw refuse("damaged");
 let anchor:NativeDirectoryAnchorV1,receipt:ReceiptV1;
 try{anchor=readNativeDirectoryAnchorV1(anchorBytes);receipt=JSON.parse(receiptBytes.toString("utf8")) as ReceiptV1;}catch{throw refuse("damaged");}
 if(receipt===null||typeof receipt!=="object"||JSON.stringify(receipt.mountDirectory)!==JSON.stringify(anchor.underlying))throw refuse("damaged");
 if(receipt.dev===file.dev&&receipt.ino===file.ino&&receipt.size===file.size&&receipt.filesystemBytes===anchor.filesystemBytes&&receipt.maximumPhysicalBytes===anchor.maximumPhysicalBytes)return{anchor,file,receipt,state:"current"};
 if(typeof receipt.maximumPhysicalBytes==="number"&&typeof receipt.filesystemBytes==="number"&&receipt.maximumPhysicalBytes<anchor.maximumPhysicalBytes&&receipt.filesystemBytes<anchor.filesystemBytes)return{anchor,file,receipt,state:"behind"};
 throw refuse("damaged");
};

const writeReceipt=(layout:NativeDirectoryLayoutV1,seen:SeenV1,files:NativeDirectoryGrowFilesV1):void=>{
 const next=join(layout.directory,growth.nextReceipt),bytes=Buffer.from(JSON.stringify({...seen.receipt,dev:seen.file.dev,ino:seen.file.ino,size:seen.file.size,filesystemBytes:seen.anchor.filesystemBytes,maximumPhysicalBytes:seen.anchor.maximumPhysicalBytes})+"\n");
 files.create(next,bytes);files.rename(next,layout.receipt);files.flush(layout.directory);
};

/** 🪺️ Whether an interrupted growth is waiting beside a partition: a staging file is left, or the anchor already holds a capacity its receipt does not describe yet. A partition whose anchor and receipt disagree otherwise is not pending (growth refuses it). */
export function nativeDirectoryGrowPendingV1(directory:string,files:NativeDirectoryGrowFilesV1=createNativeDirectoryGrowFilesV1()):boolean{
 const layout=nativeDirectoryLayoutV1(directory);
 if([growth.nextAnchor,growth.nextReceipt].some(name=>files.stat(join(directory,name))!==undefined))return true;
 try{return observe(layout,files).state==="behind";}catch{return false;}
}

/** 🛟️ Finishes or undoes an interrupted growth; only the exclusive lease holder of the partition may call it. The anchor is the one commit point: a staging anchor that was never renamed into place is removed (the old capacity stands, `rolled-back`), and an anchor that holds a larger capacity than its receipt is followed by a receipt derived from it (the new capacity stands, `completed`). Every step is idempotent, so a crash inside recovery is recovered by running it again; a pair that disagrees in any other way is refused untouched. */
export function recoverNativeDirectoryGrowV1(directory:string,files:NativeDirectoryGrowFilesV1=createNativeDirectoryGrowFilesV1()):NativeDirectoryGrowRecoveryV1{
 const layout=nativeDirectoryLayoutV1(directory);let outcome:NativeDirectoryGrowRecoveryV1="clean";
 for(const name of[growth.nextAnchor,growth.nextReceipt]){const path=join(directory,name);if(files.stat(path)!==undefined){files.remove(path);outcome="rolled-back";}}
 const seen=observe(layout,files);
 if(seen.state==="behind"){writeReceipt(layout,seen,files);return"completed";}
 if(outcome!=="clean")files.flush(directory);
 return outcome;
}

/** 🌱️ Raises the declared capacity of an idle directory partition to `capacityBytes` without moving or deleting a byte of content: the capacity is the logical cap of the anchor (the meter charges against it) and the content lives in the volume, so only the anchor and the receipt that describes it change. Steps: stage the new anchor beside the old one and make it durable, rename it over the old one (the commit), then derive the receipt from the new anchor the same way. A crash before the rename leaves the old valid state, a crash after it leaves the new anchor with a receipt that recovery completes. Cancellation is honored until the commit, never after it. Only the exclusive lease holder of the partition may call it.
 * @see ../🧬️schema/🔣️.json */
export function growNativeDirectoryV1(directory:string,capacityBytes:number,hooks:NativeDirectoryGrowHooksV1={}):Readonly<{fromBytes:number;toBytes:number}>{
 const files=hooks.files??createNativeDirectoryGrowFilesV1(),total=growth.progressSteps,progress=hooks.progress??(()=>{}),layout=nativeDirectoryLayoutV1(directory),next=join(directory,growth.nextAnchor);
 hooks.signal?.throwIfAborted();progress(0,total);
 recoverNativeDirectoryGrowV1(directory,files);
 const before=observe(layout,files),fromBytes=before.anchor.maximumPhysicalBytes;
 if(before.state!=="current")throw refuse("damaged");
 if(!Number.isSafeInteger(capacityBytes)||capacityBytes%growth.unitBytes!==0||capacityBytes<=fromBytes)throw refuse("target");
 const bytes=nativeDirectoryAnchorBytesV1({...before.anchor,filesystemBytes:capacityBytes-growth.unitBytes,maximumPhysicalBytes:capacityBytes});
 try{files.create(next,bytes);progress(1,total);hooks.signal?.throwIfAborted();files.rename(next,layout.anchor);}
 catch(error){try{files.remove(next);}catch{}throw error;}
 try{files.flush(directory);progress(2,total);writeReceipt(layout,observe(layout,files),files);}
 catch(error){try{recoverNativeDirectoryGrowV1(directory,files);}catch(second){throw new AggregateError([error,second],"Directory growth committed but not settled",{cause:error});}}
 progress(3,total);progress(total,total);
 return Object.freeze({fromBytes,toBytes:capacityBytes});
}
