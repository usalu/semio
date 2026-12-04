import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🫧️ The declared policy of the resident memory release: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const MEMORY_RELEASE_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));

const MiB=1048576;

/** ⚖️ Why a worker releases now, or undefined: never when switched off. Between owners (after the interval, which doubles with every fruitless release up to the declared limit): `resident` while the resident memory is above the declared share of what the process holds (heap plus external) and above the resident minimum, `external` while the external memory is above its minimum and a declared share of heap plus external (a swapped-out process has a small resident size and a large footprint, so this rule never looks at the resident memory). At the end of a settle round and before a seal (`settled`): whenever the footprint is above the settled minimum and the settled interval has passed. */
export function memoryReleaseDecisionV1({environment=process.env,residentBytes,heapBytes,externalBytes,lastAtMilliseconds=-Infinity,nowMilliseconds,fruitless=0,settled=false},policy=MEMORY_RELEASE_POLICY_V1){
 if(environment[policy.disableEnvironment]===policy.disabledValue)return undefined;
 if(![residentBytes,heapBytes,externalBytes,nowMilliseconds].every(Number.isFinite))return undefined;
 const footprint=heapBytes+externalBytes,elapsed=nowMilliseconds-lastAtMilliseconds;
 if(settled)return footprint>=policy.settledMinimumFootprintMegabytes*MiB&&elapsed>=policy.settledMinimumIntervalMilliseconds?"settled":undefined;
 if(elapsed<policy.minimumIntervalMilliseconds*2**Math.min(Math.max(fruitless,0),policy.backoffLimit))return undefined;
 if(residentBytes>=policy.minimumResidentMegabytes*MiB&&residentBytes*10000>footprint*policy.ratioBasisPoints)return"resident";
 if(externalBytes>=policy.externalMinimumMegabytes*MiB&&externalBytes*10000>=footprint*policy.externalShareBasisPoints)return"external";
 return undefined;
}

/** 🧪️ Whether a release freed enough to be worth repeating: the footprint or the resident memory fell by at least the declared share. */
export function memoryReleaseFruitfulV1({before,after},policy=MEMORY_RELEASE_POLICY_V1){
 const footprint=before.heapUsed+before.external,left=after.heapUsed+after.external;
 return(footprint-left)*10000>=footprint*policy.fruitlessBasisPoints||(before.rss-after.rss)*10000>=before.rss*policy.fruitlessBasisPoints;
}

/** 🧹️ One release: a full collection and a shrink, answering how long the worker paused. `collect` and `shrink` are the runtime's by default. */
export function releaseResidentMemoryV1({collect=()=>globalThis.Bun.gc(true),shrink=()=>globalThis.Bun.shrink?.(),clock=()=>performance.now()}={}){
 const started=clock();collect();shrink();
 return Object.freeze({pauseMilliseconds:Math.round(clock()-started)});
}

/** 🫧️ The release of this process: `between()` after an owner, `settled()` at the end of a settle round and before a seal. It decides from the process's own numbers, runs at most once per interval, measures what it freed and answers the row it reported (reason, resident, heap and external memory before, the pause, the footprint after and what was freed), or undefined when it did nothing. The state is the closure of the returned object. */
export function createMemoryReleaseV1({usage=()=>process.memoryUsage(),now=()=>performance.now(),environment=process.env,release=releaseResidentMemoryV1,report=()=>undefined,policy=MEMORY_RELEASE_POLICY_V1}={}){
 let lastCompletedAt=-Infinity,releases=0,paused=0,freed=0,fruitless=0;
 const attempt=settled=>{
  const at=now();
  if(at-lastCompletedAt<(settled?policy.settledMinimumIntervalMilliseconds:policy.minimumIntervalMilliseconds))return undefined;
  const before=usage(),reason=memoryReleaseDecisionV1({environment,residentBytes:before.rss,heapBytes:before.heapUsed,externalBytes:before.external,lastAtMilliseconds:lastCompletedAt,nowMilliseconds:at,fruitless,settled},policy);
  if(reason===undefined)return undefined;
  const done=release(),after=usage(),footprint=before.heapUsed+before.external,left=after.heapUsed+after.external,gone=Math.max(0,footprint-left);
  lastCompletedAt=now();
  releases++;paused+=done.pauseMilliseconds;freed+=gone;
  fruitless=memoryReleaseFruitfulV1({before,after},policy)?0:fruitless+1;
  const row=Object.freeze({reason,residentMegabytes:Math.round(before.rss/MiB),heapMegabytes:Math.round(before.heapUsed/MiB),externalMegabytes:Math.round(before.external/MiB),pauseMilliseconds:done.pauseMilliseconds,footprintAfterMegabytes:Math.round(left/MiB),freedMegabytes:Math.round(gone/MiB)});
  report(row);return row;
 };
 return Object.freeze({between:()=>attempt(false),settled:()=>attempt(true),stats:()=>({releases,pausedMilliseconds:paused,freedMegabytes:Math.round(freed/MiB),fruitless})});
}
