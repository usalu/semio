import {randomBytes} from "node:crypto";
import {constants} from "node:fs";
import {copyFile,rm,stat,writeFile} from "node:fs/promises";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const.clone;

/** 🪞️ Whether a lane base clones files of the checkout: both lie on one device and a probe file of the base clones to a sibling without error. */
export type CheckoutCloneSupportV1=Readonly<{clone:boolean;reason:"cloned"|"other-device"|"unsupported"}>;
/** 🔌️ The ports of the probe: the device of a path and the forced clone of one file, injectable for a test. */
export type CheckoutClonePortsV1=Readonly<{deviceOf?:(path:string)=>Promise<number|bigint>;clone?:(source:string,target:string)=>Promise<void>}>;

const memo=new Map<string,Promise<CheckoutCloneSupportV1>>();
const deviceOf=async(path:string):Promise<number|bigint>=>(await stat(path)).dev;
const forced=(source:string,target:string):Promise<void>=>copyFile(source,target,constants.COPYFILE_FICLONE_FORCE|constants.COPYFILE_EXCL);

/** 🔬️ Probes once per lane base and checkout whether a capture clones: the devices of `origin` and `base` must agree (a clone never crosses devices) and a probe file of `policy.clone.probeBytes` bytes written into `base` must clone to a sibling with `COPYFILE_FICLONE_FORCE`; the probe files are removed again. The answer is memoized, an aborted probe is not.
 * @see https://nodejs.org/api/fs.html#fscopyfilesrc-dest-mode
 * @see ../🧬️schema/🔣️.json */
export function checkoutCloneSupportV1(origin:string,base:string,signal?:AbortSignal,ports:CheckoutClonePortsV1={}):Promise<CheckoutCloneSupportV1>{
 const key=origin+"\n"+base,known=ports.deviceOf===undefined&&ports.clone===undefined?memo.get(key):undefined;
 if(known!==undefined)return known;
 const probe=(async():Promise<CheckoutCloneSupportV1>=>{
  signal?.throwIfAborted();
  const device=ports.deviceOf??deviceOf,clone=ports.clone??forced;
  if(await device(origin)!==await device(base))return Object.freeze({clone:false,reason:"other-device"});
  const source=join(base,policy.probeName+"-"+process.pid+"-"+randomBytes(4).toString("hex")),target=source+".c";
  try{
   await writeFile(source,Buffer.alloc(policy.probeBytes,1));
   signal?.throwIfAborted();
   try{await clone(source,target);}catch{signal?.throwIfAborted();return Object.freeze({clone:false,reason:"unsupported"});}
   return Object.freeze({clone:true,reason:"cloned"});
  }finally{await rm(source,{force:true});await rm(target,{force:true});}
 })();
 if(ports.deviceOf===undefined&&ports.clone===undefined){memo.set(key,probe);probe.catch(()=>memo.delete(key));}
 return probe;
}

/** ⚖️ Whether an accounted physical copy stays within the lane budget: a base that clones is never refused, a base that cannot clone refuses once the bytes copied so far plus the next file exceed `policy.clone.physicalBudgetBytes` (or `budget`). Pure. */
export const checkoutPhysicalCopyAllowedV1=(support:CheckoutCloneSupportV1,copiedBytes:number,nextBytes:number,budget:number=policy.physicalBudgetBytes):boolean=>support.clone||copiedBytes+nextBytes<=budget;
