import {access,opendir} from "node:fs/promises";
import {join} from "node:path";
import {setImmediate as yieldLoop} from "node:timers/promises";
import {readBoundedRecordV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const rule=schema.definitions.Policy.const.scopeDerivation;
const skip=new Set<string>(rule.skip);
type DiscoveryOptions=Readonly<{signal?:AbortSignal;maximumEntries?:number}>;

async function* directoryEntries(path:string,signal:AbortSignal|undefined):AsyncGenerator<import("node:fs").Dirent>{
 signal?.throwIfAborted();
 const handle=await opendir(path);
 try{
  for(;;){
   signal?.throwIfAborted();
   const entry=await handle.read();
   signal?.throwIfAborted();
   if(entry===null)return;
   yield entry;
  }
 }finally{await handle.close().catch(()=>undefined);}
}

function interruptible<T>(signal:AbortSignal|undefined,work:()=>Promise<T>):Promise<T>{
 if(signal===undefined)return work();
 if(signal.aborted)return Promise.reject(signal.reason);
 return new Promise<T>((resolve,reject)=>{
  const abort=()=>reject(signal.reason);
  signal.addEventListener("abort",abort,{once:true});
  void work().then(resolve,reject).finally(()=>signal.removeEventListener("abort",abort));
 });
}

/** 🗂️ Finds the root and top-level dependency owners with their own manifest and lock. */
export function readyScopeOwnersV1(root:string,signal?:AbortSignal):Promise<readonly string[]|null>{
 return interruptible(signal,async()=>{
  const owners:string[]=[rule.rootOwner];
  let remaining:number=rule.maximumEntries;
  try{
   for await(const entry of directoryEntries(root,signal)){
    if(--remaining<0)return null;
    if(!entry.isDirectory()||entry.name.startsWith(".")||entry.name==="node_modules")continue;
    const owner=join(root,entry.name);
    const present=await Promise.all([rule.ownerLockfile,rule.ownerManifest].map(name=>access(join(owner,name)).then(()=>true,()=>false)));
    signal?.throwIfAborted();
    if(present.every(Boolean))owners.push(entry.name);
   }
  }catch{signal?.throwIfAborted();return null;}
  return Object.freeze(owners.sort());
 });
}

/** 🧭️ Discovers named project folders off the event loop, with the authored entry budget and at most one project document read at a time. */
export function readyProjectRootsV1(root:string,names:readonly string[],options:DiscoveryOptions={}):Promise<ReadonlyMap<string,string>>{
 const {signal,maximumEntries=rule.maximumEntries}=options;
 return interruptible(signal,async()=>{
  const wanted=new Set(names),found=new Map<string,string>(),stack=[""];
  let remaining=Math.min(maximumEntries,rule.maximumEntries),examined=0;
  while(stack.length>0&&found.size<wanted.size&&remaining>0){
   const relative=stack.pop()!;
   try{
    for await(const entry of directoryEntries(join(root,relative),signal)){
     remaining--;
     if(++examined%rule.yieldEveryEntries===0)await yieldLoop(undefined,{signal});
     if(entry.isDirectory()){
      if(!entry.name.startsWith(".")&&!skip.has(entry.name))stack.push(relative===""?entry.name:relative+"/"+entry.name);
     }else if(entry.name===rule.projectFile){
      const record=await readBoundedRecordV1(join(root,relative,entry.name),rule.maximumProjectBytes,{signal});
      signal?.throwIfAborted();
      if(record!==undefined){
       try{
        const value=JSON.parse(record.text)?.[rule.nameKey];
        if(typeof value==="string"&&wanted.has(value)&&!found.has(value))found.set(value,relative);
       }catch{}
      }
     }
     if(remaining===0||found.size===wanted.size)break;
    }
   }catch{signal?.throwIfAborted();}
  }
  return found;
 });
}
