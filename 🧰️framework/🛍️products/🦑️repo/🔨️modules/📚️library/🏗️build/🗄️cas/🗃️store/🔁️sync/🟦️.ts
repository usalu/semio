import {createHash,randomUUID} from "node:crypto";
import {casReaderReadsPackedV1} from "../../🗜️packed/🎓️reader/🟦️.ts";
import {chmodSync,constants,copyFileSync,existsSync,mkdirSync,readFileSync,renameSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {appendCasAccessSyncV1} from "../../📒️ledger/🟦️.ts";
import {createCasGuardV1,type CasGuardV1} from "../../🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {casObjectPathV1} from "../🟦️.ts";
import {casPackedPathV1,packCasBytesSyncV1,readCasPackedSyncV1} from "../../🗜️packed/🟦️.ts";

const touched=new Map<string,number>(),writer=`${process.pid}-${randomUUID().slice(0,8)}`;
const fan=CAS_POLICY_V1.fanOutHexLength;

/** ✋ Records an access of an object with the same throttle as the asynchronous store; the table is bounded. */
export function touchCasObjectSyncV1(root:string,hash:string,nowMs:number=Date.now()):void{
 const key=root+"\0"+hash,last=touched.get(key);
 if(last!==undefined&&nowMs-last<CAS_POLICY_V1.touchGranularityMs)return;
 if(touched.size>=4096)touched.clear();
 touched.set(key,nowMs);
 try{appendCasAccessSyncV1(root,hash.slice(0,fan),writer,hash,nowMs);}catch{}
}

/** 🩹️ Whether the store already holds an object that a put may leave as it is: a raw one, or a packed one that still reads back; a damaged packed one has left when this answers `false`, so the put replaces it. */
const heldSoundV1=(root:string,hash:string):boolean=>{const raw=casObjectPathV1(root,hash,fan);return existsSync(raw)||readCasPackedSyncV1(casPackedPathV1(raw),hash)!==undefined;};

/** 📥️ Stores bytes under their sha256 in the host store (atomic rename, read-only, one copy per host) and returns the digest; an existing object is only touched. For callers that cannot await. A new object is admitted first: a partition at its critical share refuses the write with the typed low-space refusal, a store or partition above its high watermark starts the collection in the background, and a write that fails on a full disk starts it too. */
export function putCasObjectSyncV1(root:string,bytes:Uint8Array|string,guard:CasGuardV1=createCasGuardV1({root})):string{
 const hash=createHash("sha256").update(bytes).digest("hex");
 if(heldSoundV1(root,hash)){touchCasObjectSyncV1(root,hash);return hash;}
 const size=typeof bytes==="string"?Buffer.byteLength(bytes):bytes.byteLength;
 guard.admitSync(size);
 const directory=join(root,"v1","t");mkdirSync(directory,{recursive:true});
 const temporary=join(directory,`${writer}-${randomUUID().slice(0,12)}`);
 try{writeFileSync(temporary,bytes);}catch(error){rmSync(temporary,{force:true});guard.relieve(error);throw error;}
 placeCasObjectSyncV1(root,temporary,hash,size,guard);return hash;
}

function placeCasObjectSyncV1(root:string,temporary:string,hash:string,size:number,guard:CasGuardV1,packed=false):void{
 const raw=casObjectPathV1(root,hash,fan),target=packed?casPackedPathV1(raw):raw;mkdirSync(dirname(target),{recursive:true});
 try{renameSync(temporary,target);}catch(error){rmSync(temporary,{force:true});if(!existsSync(target))throw error;}
 try{chmodSync(target,0o444);}catch{}
 guard.account(size);touchCasObjectSyncV1(root,hash);
}

/** 🪞️ Copies `source` to the new path `destination` as a copy-on-write clone where the volume makes them (APFS `clonefile`, Btrfs and XFS reflink), so both share their blocks until one is written; a plain copy elsewhere, across volumes included.
 * @see https://nodejs.org/api/fs.html#fscopyfilesyncsrc-dest-mode */
export function cloneOrCopyFileSyncV1(source:string,destination:string):void{
 try{copyFileSync(source,destination,constants.COPYFILE_FICLONE_FORCE);}
 catch{rmSync(destination,{force:true});copyFileSync(source,destination);}
}

/** 🐣️ {@link cloneOrCopyFileSyncV1} for a new object of a store: a clone and a Windows copy keep the modification time (and the read-only attribute) of `source`, while a store takes that time for the birth of an object (it sweeps old temporaries, protects young objects and orders the others by it), so the copy is stamped with the present. */
export function bearCopySyncV1(source:string,destination:string):void{
 cloneOrCopyFileSyncV1(source,destination);chmodSync(destination,0o644);const now=new Date();utimesSync(destination,now,now);
}

const sharesVolumeV1=(root:string,source:string):boolean=>{try{return statSync(root).dev===statSync(source).dev;}catch{return true;}};

/** 📥️ {@link putCasObjectSyncV1} for bytes that already are a file, named by the digest of what it holds; returns that digest and the size of the content. On the volume of the store the object is a clone of the file ({@link bearCopySyncV1}) and costs no blocks; on another volume every byte is paid for, so the object is kept packed when that pays (`🗜️packed`): the store then holds several times as many units under the same cap. */
export function putCasFileSyncV1(root:string,source:string,guard:CasGuardV1=createCasGuardV1({root}),shares:(root:string,source:string)=>boolean=sharesVolumeV1):{hash:string;size:number}{
 const bytes=readFileSync(source),known=createHash("sha256").update(bytes).digest("hex");
 if(heldSoundV1(root,known)){touchCasObjectSyncV1(root,known);return{hash:known,size:bytes.length};}
 const directory=join(root,"v1","t");mkdirSync(directory,{recursive:true});
 const packed=shares(root,source)||!casReaderReadsPackedV1()?undefined:packCasBytesSyncV1(bytes);
 guard.admitSync(packed?.byteLength??bytes.length);
 const temporary=join(directory,`${writer}-${randomUUID().slice(0,12)}`);
 try{
  if(packed!==undefined){writeFileSync(temporary,packed);placeCasObjectSyncV1(root,temporary,known,packed.byteLength,guard,true);return{hash:known,size:bytes.length};}
  bearCopySyncV1(source,temporary);
  const held=readFileSync(temporary),hash=createHash("sha256").update(held).digest("hex");
  placeCasObjectSyncV1(root,temporary,hash,held.length,guard);return{hash,size:held.length};
 }catch(error){rmSync(temporary,{force:true});guard.relieve(error);throw error;}
}

/** 📖️ Reads an object completely; absent (never stored, or collected by the host policy) is `undefined`, a plain miss. */
export function readCasObjectSyncV1(root:string,hash:string):Buffer|undefined{
 const raw=casObjectPathV1(root,hash,fan);let bytes:Buffer|undefined;
 try{bytes=readFileSync(raw);}catch{bytes=readCasPackedSyncV1(casPackedPathV1(raw),hash);}
 if(bytes!==undefined)touchCasObjectSyncV1(root,hash);
 return bytes;
}

/** 📤️ Writes an object to the new path `destination`: a raw one as a clone ({@link cloneOrCopyFileSyncV1}), a packed one unpacked; `false`, leaving no file, when the store does not hold it. */
export function restoreCasObjectSyncV1(root:string,hash:string,destination:string):boolean{
 const raw=casObjectPathV1(root,hash,fan);
 if(existsSync(raw)){cloneOrCopyFileSyncV1(raw,destination);return true;}
 const bytes=readCasPackedSyncV1(casPackedPathV1(raw),hash);if(bytes===undefined)return false;
 writeFileSync(destination,bytes);return true;
}

/** 🔎️ Whether an object is in the host store. */
export const hasCasObjectSyncV1=(root:string,hash:string):boolean=>{const raw=casObjectPathV1(root,hash,fan);return[raw,casPackedPathV1(raw)].some(path=>{try{return statSync(path).isFile();}catch{return false;}});};
