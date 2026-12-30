import {existsSync,readdirSync,renameSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
/** 🏷️ The declared record of an overlay base (`./🧬️schema/🔣️.json`). */
export const LAND_CHECKOUT_PROTOCOL_V1=Object.freeze({...protocol});
/** 🪪️ The path and the identity (device and inode) of the root of one checkout. */
export type LandCheckoutRecordV1=Readonly<{version:1;root:string;dev:number;ino:number}>;
/** 🪪️ The identity of a directory, `null` when it does not exist. */
export type LandCheckoutIdentityV1=Readonly<{dev:number;ino:number}>|null;

/** 🔎️ Reads the identity of a checkout root, `null` when the root is gone or not a directory. */
export function landCheckoutIdentityV1(root:string):LandCheckoutIdentityV1{
 try{const row=statSync(root);return row.isDirectory()?Object.freeze({dev:Number(row.dev),ino:Number(row.ino)}):null;}catch{return null;}
}

/** 📄️ The file of the record of an overlay base: beside the base, never inside it. */
export const landCheckoutRecordPathV1=(base:string):string=>base+protocol.recordSuffix;

/** ✍️ Leaves the record of a checkout beside the base of its overlays, atomically and only when it differs from the one there; nothing is written for a root that is not a directory. */
export function writeLandCheckoutRecordV1(base:string,root:string):void{
 const identity=landCheckoutIdentityV1(root);
 if(identity===null)return;
 const record:LandCheckoutRecordV1={version:1,root,...identity},path=landCheckoutRecordPathV1(base),current=readLandCheckoutRecordV1(base);
 if(current!==null&&current.root===root&&current.dev===identity.dev&&current.ino===identity.ino)return;
 const temporary=path+"."+process.pid;
 writeFileSync(temporary,JSON.stringify(record)+"\n");renameSync(temporary,path);
}

/** 📖️ Reads the record of a base, `null` when there is none or it is not a record of this protocol. */
export function readLandCheckoutRecordV1(base:string):LandCheckoutRecordV1|null{
 try{
  const text=landLiveTextV1(landCheckoutRecordPathV1(base));
  if(text.length>protocol.maximumRecordBytes)return null;
  const row=JSON.parse(text) as Partial<LandCheckoutRecordV1>;
  return row.version===1&&typeof row.root==="string"&&row.root!==""&&Number.isSafeInteger(row.dev)&&Number.isSafeInteger(row.ino)?Object.freeze({version:1,root:row.root,dev:row.dev!,ino:row.ino!}):null;
 }catch{return null;}
}

/** ⚖️ Whether the checkout of a record is gone: its root does not exist any more or is another directory than the one recorded. A base without a record is never gone (it may belong to a checkout of an older tool). Pure. */
export function landCheckoutGoneV1(record:LandCheckoutRecordV1|null,current:LandCheckoutIdentityV1):boolean{
 return record!==null&&(current===null||current.dev!==record.dev||current.ino!==record.ino);
}

/** 🔒️ Whether a live process holds an overlay of the base: a `<overlay>.lock` folder whose `pid` names a process that lives. */
export function landOverlayBaseLockedV1(base:string,alive:(pid:number)=>boolean):boolean{
 try{
  return readdirSync(base).some(name=>{
   if(!name.endsWith(protocol.lockSuffix))return false;
   try{const pid=Number(landLiveTextV1(join(base,name,protocol.lockPidName)));return Number.isSafeInteger(pid)&&pid>0&&alive(pid);}catch{return false;}
  });
 }catch{return false;}
}

/** 🧹️ Whether the whole base of overlays belongs to a checkout that is gone and may be removed now: the record names a vanished or replaced root and no live process holds an overlay of it. The decision of the sweep (`land-overlays`).
 * @see ./🧪️tests/🟦️.ts */
export function landOverlayBaseOrphanedV1(base:string,alive:(pid:number)=>boolean,identityOf:(root:string)=>LandCheckoutIdentityV1=landCheckoutIdentityV1):boolean{
 const record=readLandCheckoutRecordV1(base);
 return record!==null&&existsSync(base)&&landCheckoutGoneV1(record,identityOf(record.root))&&!landOverlayBaseLockedV1(base,alive);
}
