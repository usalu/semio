import {totalmem} from "node:os";
import {systemDarwinFootprintPortV1,type DarwinFootprintPortV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts";
import {parseSmapsRollupV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;

/** 🧠️ The numbers of the memory bounds, as authored in `./🧬️schema/🔣️.json`. */
export const REMOTE_CACHE_MEMORY_POLICY_V1=Object.freeze({...policy});

/** 📏️ The byte bounds of one host: where the governor starts to collect and to admit fewer exchanges (`softBytes`), where it collects at once, drops its caches and admits one exchange at a time (`hardBytes`), what the sealed exchanges in flight may hold together (`bufferBytes`) and what the index of the store may take (`indexBytes`, `indexPercentOfSoft` of the soft bound: the store holds at most as many entries as rows of its measured size fit, so the retained set stays below the soft bound whatever the directory holds). */
export type RemoteCacheMemoryBoundsV1=Readonly<{softBytes:number;hardBytes:number;bufferBytes:number;indexBytes:number}>;

/** 🚦️ How much the server holds back: `0` normal, `1` above the soft bound, `2` above the hard bound. */
export type RemoteCacheMemoryLevelV1=0|1|2;

/** 🧾️ The typed record of one change of level, with its sentence in both languages: what was measured, the bounds it was measured against, how often the runtime was asked to collect and the caches dropped so far (`soft`/`hard`: the level entered, `calm`: back to normal).
 * @see ./🧬️schema/🔣️.json */
export type RemoteCacheMemoryRecordV1=Readonly<{version:1;stage:"soft"|"hard"|"calm";heapBytes:number;softBytes:number;hardBytes:number;hostBytes:number;reclaims:number;sheds:number;atMs:number;text:Readonly<{en:string;de:string}>}>;

const share=(bytes:number,percent:number):number=>Math.floor(bytes*percent/100);
const size=(bytes:number):string=>bytes>=1073741824?`${Math.round(bytes/1073741824*100)/100} GiB`:`${Math.round(bytes/1048576)} MiB`;

/** 📐️ Derives the bounds from the memory of the host: soft = max(floor, share), hard = min(ceiling, max(share, soft)), soft at most hard; the buffer bound is a share with a floor, the index bound a share of soft.
 * @see ./🧪️tests/🐍️.py */
export function remoteCacheMemoryBoundsV1(hostBytes:number):RemoteCacheMemoryBoundsV1{
 const wanted=Math.max(policy.softFloorBytes,share(hostBytes,policy.softPercentOfHost)),hardBytes=Math.min(policy.hardCeilingBytes,Math.max(share(hostBytes,policy.hardPercentOfHost),wanted));
 const softBytes=Math.min(wanted,hardBytes);
 return Object.freeze({softBytes,hardBytes,bufferBytes:Math.max(policy.bufferFloorBytes,share(hostBytes,policy.bufferPercentOfHost)),indexBytes:share(softBytes,policy.indexPercentOfSoft)});
}

/** 🗣️ One sentence of the memory texts in both languages, `English / Deutsch`. */
export function remoteCacheMemoryTextV1(key:keyof typeof texts.en,fields:Readonly<Record<string,string|number>>):Readonly<{en:string;de:string}>{
 const fill=(language:"en"|"de"):string=>texts[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""));
 return Object.freeze({en:fill("en"),de:fill("de")});
}

/** 🛡️ What the governor does with one sample: the level after it, whether it asked the runtime to collect in the background (`reclaim`: `"async"`, never a collection that waits) and whether it dropped the caches (`shed`). */
export type RemoteCacheMemoryDecisionV1=Readonly<{level:RemoteCacheMemoryLevelV1;reclaim:"async"|null;shed:boolean}>;

/** 🛡️ Judges the heap of the process and never ends it and never blocks it: a sample above the hard bound is level 2, above the soft bound level 1, and a level ends only when the heap is at most `relaxPercent` of its bound (no flapping at the edge). At level 1 and 2 the runtime is asked to collect in the background every `reclaimEverySamples` samples, at level 2 the caches that are rebuilt on demand are dropped every `shedEverySamples` samples; entering a level acts at once. An action that does not lower the heap by `gainPercent` of what it was at the previous collection request doubles the wait before the next one (at most `maxReclaimEverySamples` for collecting, `maxShedEverySamples` for shedding), an action that does resets the wait, so a live set above the bound costs one background collection a minute instead of a synchronous full collection a second. `level` tells the server how much to admit, `report` receives the typed record of every change of level, `tick` is one sample (the timer calls it, tests call it with an injected `measure` and clock).
 * @see ./🧪️tests/🐍️.py */
export function createRemoteCacheMemoryGovernorV1(input:Readonly<{hostBytes:number;measure:()=>number;reclaim?:()=>void;shed?:()=>void;now?:()=>number;bounds?:RemoteCacheMemoryBoundsV1;report?:(record:RemoteCacheMemoryRecordV1)=>void}>):Readonly<{tick():RemoteCacheMemoryDecisionV1;level():RemoteCacheMemoryLevelV1;bounds:RemoteCacheMemoryBoundsV1;counts():Readonly<{reclaims:number;sheds:number}>}>{
 const bounds=input.bounds??remoteCacheMemoryBoundsV1(input.hostBytes),clock=input.now??Date.now,relax=(limit:number):number=>share(limit,policy.relaxPercent);
 let level:RemoteCacheMemoryLevelV1=0,sinceReclaim=0,sinceShed=0,strikes=0,requested:number|undefined,reclaims=0,sheds=0;
 const wait=(base:number,cap:number):number=>Math.min(cap,base*2**Math.min(strikes,30));
 const tick=():RemoteCacheMemoryDecisionV1=>{
  const heap=input.measure(),above:RemoteCacheMemoryLevelV1=heap>bounds.hardBytes?2:heap>bounds.softBytes?1:0;
  const held:RemoteCacheMemoryLevelV1=level===2&&heap>relax(bounds.hardBytes)?2:level>=1&&heap>relax(bounds.softBytes)?1:0,next:RemoteCacheMemoryLevelV1=Math.max(above,held) as RemoteCacheMemoryLevelV1;
  const entered=next>level;
  if(next===0){sinceReclaim=0;sinceShed=0;strikes=0;requested=undefined;}
  else{
   if(entered){strikes=0;requested=undefined;sinceReclaim=policy.maxReclaimEverySamples;if(next===2)sinceShed=policy.maxShedEverySamples;}
   else{sinceReclaim++;if(next===2)sinceShed++;}
  }
  let reclaim:"async"|null=null,shed=false;
  if(next>=1&&sinceReclaim>=wait(policy.reclaimEverySamples,policy.maxReclaimEverySamples)){
   if(requested!==undefined)strikes=heap*100>requested*(100-policy.gainPercent)?strikes+1:0;
   sinceReclaim=0;requested=heap;reclaim="async";reclaims++;input.reclaim?.();
  }
  if(next===2&&sinceShed>=wait(policy.shedEverySamples,policy.maxShedEverySamples)){sinceShed=0;shed=true;sheds++;input.shed?.();}
  if(next!==level){
   const stage=next===0?"calm":next===2?"hard":"soft",fields={heap:size(heap),soft:size(bounds.softBytes),hard:size(bounds.hardBytes),host:size(input.hostBytes),percent:policy.softPercentOfHost};
   input.report?.(Object.freeze({version:1,stage,heapBytes:heap,softBytes:bounds.softBytes,hardBytes:bounds.hardBytes,hostBytes:input.hostBytes,reclaims,sheds,atMs:clock(),text:remoteCacheMemoryTextV1(stage,fields)}));
  }
  level=next;
  return Object.freeze({level,reclaim,shed});
 };
 return Object.freeze({tick,level:()=>level,bounds,counts:()=>({reclaims,sheds})});
}

/** 📡️ The heap the governor judges: the size of the runtime heap (`bun:jsc` `heapSize`, constant time; `heapStats` walks every object, 260 ms for 10 million of them, so sampling it four times a second kept a cache with 100 million objects busy for seconds at a time and starved the very work that frees memory), or the heap and external memory of the process where the runtime has no such report.
 * @see ./🧪️tests/🟦️.ts */
export async function remoteCacheHeapMeasureV1():Promise<()=>number>{
 try{const jsc=await import("bun:jsc") as {heapSize():number};if(typeof jsc.heapSize!=="function")throw Error("no heapSize");jsc.heapSize();return ()=>jsc.heapSize();}
 catch{return ()=>{const usage=process.memoryUsage();return usage.heapUsed+usage.external;};}
}

/** 📐️ The footprint the operating system charges this process, read through the probe the host warden and the admission gate use (`📡️sampling`): on macOS `phys_footprint` through the native libproc port (the number `footprint -p` shows: the dirty and compressed pages the allocator keeps, which is more than the heap after a collection: 12/06 the heap swung between 0.6 and 3.9 GiB while the footprint stood at 5.9 to 7.2 GiB and peaked at 15 GB), on Linux the proportional plus swapped proportional set size of `/proc/self/smaps_rollup`, elsewhere the resident set; one probe and one definition of memory for admission, warden and governor. `undefined` where nothing can be read.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts
 * @see ./🧪️tests/🟦️.ts */
export async function remoteCacheFootprintMeasureV1(platform:NodeJS.Platform=process.platform,ports:Readonly<{darwin?:DarwinFootprintPortV1|null;readSmaps?:()=>string}>={}):Promise<(()=>number)|undefined>{
 try{
  if(platform==="darwin"){
   const port=ports.darwin===undefined?systemDarwinFootprintPortV1(platform):ports.darwin;
   if(port===null)throw Error("no native footprint");
   const read=():number=>port.footprint(process.pid)??0;
   if(read()<=0)throw Error("no rusage");
   return read;
  }
  if(platform==="linux"){
   const {readFileSync}=await import("node:fs"),text=ports.readSmaps??(():string=>readFileSync("/proc/self/smaps_rollup","utf8")),read=():number=>(parseSmapsRollupV1(text())??0)*1024;
   if(read()<=0)throw Error("no smaps_rollup");
   return read;
  }
 }catch{}
 return typeof process.memoryUsage?.rss==="function"?()=>process.memoryUsage.rss():undefined;
}

/** 📡️ What the governor judges: the larger of the runtime heap and the footprint of the process, so a bound is a bound of what the host really gives to the process, not of the part of it the runtime accounts for. */
export async function remoteCacheMemoryMeasureV1(platform:NodeJS.Platform=process.platform):Promise<()=>number>{
 const heap=await remoteCacheHeapMeasureV1(),footprint=await remoteCacheFootprintMeasureV1(platform);
 return footprint===undefined?heap:()=>Math.max(heap(),footprint());
}

/** 🫀️ Starts the governor on the real clock: a timer that samples the memory (footprint of the process, never less than its heap) every `sampleMilliseconds`; the default collection asks the runtime to collect in the background (`Bun.gc(false)`, never waiting). Returns `stop`, the live `level` and the bounds. The host memory is the total memory of the machine. */
export async function startRemoteCacheMemoryGovernorV1(input:Readonly<{bounds?:RemoteCacheMemoryBoundsV1;shed?:()=>void;report?:(record:RemoteCacheMemoryRecordV1)=>void;hostBytes?:number;measure?:()=>number;reclaim?:()=>void;sampleMilliseconds?:number}>):Promise<Readonly<{stop():void;level():RemoteCacheMemoryLevelV1;bounds:RemoteCacheMemoryBoundsV1}>>{
 const governor=createRemoteCacheMemoryGovernorV1({hostBytes:input.hostBytes??totalmem(),measure:input.measure??await remoteCacheMemoryMeasureV1(),...input.bounds===undefined?{}:{bounds:input.bounds},reclaim:input.reclaim??(()=>{Bun.gc(false);}),...input.shed===undefined?{}:{shed:input.shed},...input.report===undefined?{}:{report:input.report}}),timer=setInterval(()=>{governor.tick();},input.sampleMilliseconds??policy.sampleMilliseconds);
 timer.unref();
 return Object.freeze({stop(){clearInterval(timer);},level:governor.level,bounds:governor.bounds});
}

/** ♻️ Whether a cache that has stood above its hard bound since `hardSinceMs` (`undefined` while it is below) has outlived `recycleAfterSeconds`: dropping the caches did not bring it back, so the heap holds what no cache owns and only a fresh process frees it, taken over by a successor that binds the port first.
 * @see ./🧬️schema/🔣️.json */
export const remoteCacheRecycleDueV1=(hardSinceMs:number|undefined,nowMs:number,seconds:number=policy.recycleAfterSeconds):boolean=>hardSinceMs!==undefined&&nowMs-hardSinceMs>=seconds*1000;

/** 🪣️ One exchange of a buffer budget: `reserve` adds `copies` times the given bytes to what the exchange holds and answers whether it fits (an exchange that is the only one in flight always fits, so no body is refused for ever); `release` gives back everything it holds, once. */
export type RemoteCacheBufferExchangeV1=Readonly<{reserve(bytes:number):boolean;release():void}>;

/** 🪣️ The memory the buffered copies of requests and the working chunks of replies in flight may take together; `used` is the reserved sum, `bytes` the bound at normal level.
 * @see ./🧬️schema/🔣️.json */
export type RemoteCacheBufferBudgetV1=Readonly<{open():RemoteCacheBufferExchangeV1;used():number;bytes:number}>;

/** 🪣️ Creates a buffer budget of `bytes` where an exchange reserves `copies` times its size; `level` (the governor's) shrinks what other exchanges may add: a quarter of the bytes at level 1, nothing at level 2 (then the only exchange in flight is the only one admitted). */
export function createRemoteCacheBufferBudgetV1(input:Readonly<{bytes:number;copies?:number;level?:()=>RemoteCacheMemoryLevelV1}>):RemoteCacheBufferBudgetV1{
 const copies=input.copies??policy.bufferCopies;let used=0,exchanges=0;
 const allowed=():number=>{const level=input.level?.()??0;return level===0?input.bytes:level===1?share(input.bytes,policy.softBufferPercent):0;};
 return Object.freeze({bytes:input.bytes,used:()=>used,open:()=>{
  let held=0,released=false;exchanges++;
  return Object.freeze({
   reserve:(bytes:number)=>{const add=Math.max(0,Math.floor(bytes))*copies;if(exchanges>1&&used+add>allowed())return false;used+=add;held+=add;return true;},
   release:()=>{if(released)return;released=true;used-=held;exchanges--;},
  });
 }});
}

/** 💬️ The refusal sentence of a buffer budget in both languages, `English / Deutsch`. */
export function remoteCacheBufferRefusalV1(budget:Pick<RemoteCacheBufferBudgetV1,"bytes"|"used">):string{
 const text=remoteCacheMemoryTextV1("busy",{used:size(budget.used()),budget:size(budget.bytes)});return `${text.en} / ${text.de}`;
}
