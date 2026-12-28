import {existsSync,lstatSync,readdirSync,realpathSync} from "node:fs";
import {rename,rm} from "node:fs/promises";
import {dirname,join,relative,resolve,sep,basename} from "node:path";
import {setImmediate as yieldTurn,setTimeout as delay} from "node:timers/promises";
import {CACHE_RUNTIME_V1} from "../../../../💾️storage/🧾️ledger/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📶️ Reports visited entries, scanned groups, and finished removals to the owning collector. */
export type CargoGcProgressV1=(done:number,total:number,phase:"scan"|"measure"|"remove",path:string)=>unknown;

/** 🎛️ Connects a Cargo collector to its original cancellation, progress, and deletion ports. */
export type CargoGcControlV1=Readonly<{signal?:AbortSignal;progress?:CargoGcProgressV1;remove?:(path:string)=>Promise<void>}>;

/** 📏️ Measures each file's share of allocated blocks without following links, yielding between bounded batches. */
export async function allocatedCargoBytesV1(path:string,limit:number,control:CargoGcControlV1):Promise<number>{
 const {signal,progress}=control;
 let bytes=0,entries=0;
 const stack=[path];
 signal?.throwIfAborted();
 scan:while(stack.length){
  const parent=stack.pop()!;
  let children;
  try{children=readdirSync(parent,{withFileTypes:true});}catch{continue;}
  for(const child of children){
   if(entries===limit)break scan;
   const full=join(parent,child.name);
   let info;
   try{info=lstatSync(full);}catch{}
   if(info?.isDirectory())stack.push(full);
   else if(info&&!info.isSymbolicLink())bytes+=Math.round((info.blocks??Math.ceil(info.size/512))*512/Math.max(1,info.nlink));
   if(++entries%CACHE_RUNTIME_V1.checkEvery===0){
    await progress?.(entries,0,"measure",path);
    await yieldTurn();
    signal?.throwIfAborted();
   }
  }
 }
 if(entries%CACHE_RUNTIME_V1.checkEvery!==0)await progress?.(entries,entries,"measure",path);
 signal?.throwIfAborted();
 return bytes;
}

/** 🚧️ Names why a removal is refused, as declared by the [tree schema](./🧬️schema/🔣️.json). */
export type CargoGcRefusalReasonV1=keyof typeof schema.definitions.Messages.const;

/** 🗣️ Renders one refusal in one language with its path and root filled in. */
export function cargoGcRefusalTextV1(reason:CargoGcRefusalReasonV1,language:"en"|"de",path:string,root:string):string{
 return schema.definitions.Messages.const[reason][language].replaceAll("{path}",path).replaceAll("{root}",root);
}

function physicalPathV1(path:string):string{
 const absolute=resolve(path),parent=dirname(absolute);
 if(parent===absolute)return absolute;
 const tail:string[]=[basename(absolute)];
 let head=parent;
 while(!existsSync(head)&&dirname(head)!==head){tail.unshift(basename(head));head=dirname(head);}
 return join(realpathSync(head),...tail);
}

function worktreeTopV1(path:string):string|null{
 for(let at=dirname(path);;at=dirname(at)){
  if(existsSync(join(at,schema.definitions.Policy.const.worktreeMarker)))return at;
  if(dirname(at)===at)return null;
 }
}

/** 🛡️ Decides whether a candidate may be removed below a cache root: the root itself, paths leaving it through links or parent steps, tracked worktree sources and unverifiable roots are refused; a link inside the root is removed as a link only. */
export function cargoGcRefusalV1(path:string,root:string):CargoGcRefusalReasonV1|null{
 let physicalRoot:string,physical:string;
 try{physicalRoot=realpathSync(root);physical=physicalPathV1(resolve(path));}catch{return "unverifiable";}
 if(physical===physicalRoot)return "root";
 if(!physical.startsWith(physicalRoot.endsWith(sep)?physicalRoot:physicalRoot+sep))return "outside";
 const top=worktreeTopV1(physical);
 if(top===null)return null;
 const inside=relative(top,physical).split(sep).join("/");
 return schema.definitions.Policy.const.cacheRoots.some(cache=>inside===cache||inside.startsWith(cache+"/"))?null:"worktree";
}

/** ⛔️ Throws the refusal in English and German when the candidate may not be removed below the root. */
export function assertCargoGcRemovalV1(path:string,root:string):void{
 const reason=cargoGcRefusalV1(path,root);
 if(reason!==null)throw Error(`${cargoGcRefusalTextV1(reason,"en",path,root)}\n${cargoGcRefusalTextV1(reason,"de",path,root)}`);
}

/** 🧷️ The physical operations of a removal that a refilling compiler or a full disk can interrupt. */
export type ResilientRemovalPortsV1=Readonly<{rm(path:string):Promise<unknown>;rename(from:string,to:string):Promise<unknown>;sleep(milliseconds:number):Promise<unknown>}>;
const RESILIENT_PORTS:ResilientRemovalPortsV1=Object.freeze({rm:(path:string)=>rm(path,{recursive:true,force:true}),rename,sleep:(milliseconds:number)=>delay(milliseconds)});

/** 🔁️ Removes a tree and survives its refill: `ENOTEMPTY` is retried with the declared backoff, then the tree is renamed aside and removed there; what still refills stays as that sibling for a later collection. Every other error is thrown. */
export async function removeTreeResilientV1(path:string,ports:ResilientRemovalPortsV1=RESILIENT_PORTS):Promise<void>{
 const gone=async(target:string):Promise<boolean>=>{try{await ports.rm(target);return true;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOTEMPTY")throw error;return false;}};
 for(const wait of schema.definitions.Policy.const.refillBackoffMilliseconds){if(await gone(path))return;await ports.sleep(wait);}
 if(await gone(path))return;
 const aside=`${path}.removing-${process.pid}-${Date.now()}`;
 await ports.rename(path,aside);
 await gone(aside);
}

/** 🗑️ Deletes a candidate using the owner's physical removal operation when supplied, after the removal guard when a root is given. */
export async function removeCargoGcTreeV1(path:string,control:CargoGcControlV1,root?:string):Promise<void>{
 control.signal?.throwIfAborted();
 if(root!==undefined)assertCargoGcRemovalV1(path,root);
 if(control.remove)await control.remove(path);
 else await removeTreeResilientV1(path);
}
