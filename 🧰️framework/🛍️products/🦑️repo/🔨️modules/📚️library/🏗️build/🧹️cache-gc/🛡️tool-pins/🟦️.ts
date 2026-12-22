import {existsSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const CACHE_GC_TOOL_PINS_V1=schema.definitions.Policy.const;
type MessageKeyV1=keyof typeof CACHE_GC_TOOL_PINS_V1.messages;

/** 🗣️ One bilingual line of the policy, both languages joined because a run never assumes one. */
export function cacheGcPinTextV1(key:MessageKeyV1,values:Readonly<Record<string,string|number>>={}):string{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 const row=CACHE_GC_TOOL_PINS_V1.messages[key];
 return fill(row.en)+" / "+fill(row.de);
}

/** 📌️ Required pinned paths absent under `root`; optional receipt caches stay protected without being required. */
export function cacheGcPinsMissingV1(root:string):readonly string[]{return CACHE_GC_TOOL_PINS_V1.pins.filter(pin=>!CACHE_GC_TOOL_PINS_V1.optionalPins.includes(pin)&&!existsSync(join(root,pin)));}

/** 🧭️ Whether a collection may remove a pinned tool path and so owes the tool verification: the whole collection and any selection of an area that holds the pins do; a bounded maintenance collection of other areas (scratch, temporary or build caches) never needs the tool registry nor its native dependencies, so the verification stays unloaded. */
export function cacheGcVerifiesToolsV1(only:ReadonlySet<string>|undefined):boolean{
 return only===undefined||only.size===0||[...only].some(id=>(CACHE_GC_TOOL_PINS_V1.verifiedAreas as readonly string[]).includes(id));
}

/** 🚦️ Failed or cancelled collections never start tool verification. */
export const cacheGcShouldVerifyV1=(code:number,aborted:boolean,only:ReadonlySet<string>|undefined):boolean=>code===0&&!aborted&&cacheGcVerifiesToolsV1(only);

/** 🎯️ Selects only the tools whose pinned Cargo home can be affected by collection. */
export function cacheGcToolSelectionV1(only:ReadonlySet<string>|undefined):readonly string[]{
 return only!==undefined&&only.size>0&&[...only].every(id=>(CACHE_GC_TOOL_PINS_V1.boundedAreas as readonly string[]).includes(id))?CACHE_GC_TOOL_PINS_V1.rustScopedTools:CACHE_GC_TOOL_PINS_V1.setupSelection;
}

export type ToolReadinessPortsV1=Readonly<{
  missingBefore:readonly string[];
  missing():readonly string[];
  verifyRegistry(names:readonly string[],excluded:readonly string[]):Promise<boolean>;
  repair(names:readonly string[],excluded:readonly string[]):Promise<void>;
  write(line:string):void;
  signal?:AbortSignal;
}>;

/** 🧾️ Keeps the selected-tool report when verification fails. */
export async function verifySelectedToolsV1(run:(write:(line:string)=>void)=>Promise<number>,write:(line:string)=>void):Promise<boolean>{
 const lines:string[]=[],code=await run(line=>lines.push(line));
 if(code!==0)for(const line of lines)write(line);
 return code===0;
}

/** 🩺️ Checks the selected tools and the pinned Cargo home after a collection and repairs them through `repo tools setup` when the collection removed something that was there, never provisioning tools that were absent before it, leaving out the tool kinds reclaiming does not need (such as bazel, owned by its backend installer); returns whether they are ready at the end. */
export async function verifyToolsAfterGcV1(ports:ToolReadinessPortsV1):Promise<boolean>{
 const absent=async()=>{ports.signal?.throwIfAborted();const missing=[...ports.missing()];if(!await ports.verifyRegistry(CACHE_GC_TOOL_PINS_V1.setupSelection,CACHE_GC_TOOL_PINS_V1.setupExcluded))missing.push("tool registry");ports.signal?.throwIfAborted();return missing;};
 ports.write(cacheGcPinTextV1("skipped",{kinds:CACHE_GC_TOOL_PINS_V1.setupExcluded.join(", ")}));
 ports.signal?.throwIfAborted();const before=[...ports.missing()];
 if(ports.missingBefore.length>0&&before.every(pin=>ports.missingBefore.includes(pin))){ports.write(cacheGcPinTextV1("unprovisioned",{missing:before.join(", ")}));return true;}
 if(before.length===0){const result=await absent();if(result.length===0){ports.write(cacheGcPinTextV1("ready"));return true;}before.push(...result);}
 ports.write(cacheGcPinTextV1("repairing",{missing:before.join(", ")}));
 let reason="";
 try{await ports.repair(CACHE_GC_TOOL_PINS_V1.setupSelection,CACHE_GC_TOOL_PINS_V1.setupExcluded);ports.signal?.throwIfAborted();}catch(error){ports.signal?.throwIfAborted();reason=String((error as Error).message);}
 const after=await absent();
 if(after.length===0){ports.write(cacheGcPinTextV1("repaired"));return true;}
 ports.write(cacheGcPinTextV1("failed",{missing:after.join(", "),reason:reason===""?"-":reason}));
 return false;
}

export type SingleCacheGcPortsV1=Readonly<{
  acquire(resource:string,timeoutMs:number):Promise<Readonly<{release():void|Promise<void>}>>;
  write(line:string):void;
}>;

function holderOfV1(error:unknown):string{
 const texts=(error as {texts?:{en:string;de:string}}).texts;
 return texts===undefined?cacheGcPinTextV1("unknownHolder"):texts.en+" / "+texts.de;
}

const timedOutV1=(error:unknown):boolean=>/timed out/iu.test(String((error as Error).message));

/** 🔒️ Runs a collection as the only `repo cache gc` of the machine: a second invocation names the holder, waits up to the policy bound and then refuses with a clear message instead of churning the same images. */
export async function withSingleCacheGcV1<T>(root:string,ports:SingleCacheGcPortsV1,run:()=>Promise<T>):Promise<T>{
 const resource=CACHE_GC_TOOL_PINS_V1.instanceResource+root,seconds=Math.round(CACHE_GC_TOOL_PINS_V1.waitMilliseconds/1000);
 let lease:Readonly<{release():void|Promise<void>}>;
 try{lease=await ports.acquire(resource,0);}
 catch(first){
  if(!timedOutV1(first))throw first;
  ports.write(cacheGcPinTextV1("waiting",{holder:holderOfV1(first),seconds}));
  try{lease=await ports.acquire(resource,CACHE_GC_TOOL_PINS_V1.waitMilliseconds);}
  catch(second){
   if(!timedOutV1(second))throw second;
   throw new Error(cacheGcPinTextV1("refused",{holder:holderOfV1(second),seconds}));
  }
 }
 try{return await run();}finally{await lease.release();}
}
