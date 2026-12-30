import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⚙️ The authored admission and reclaim-verdict rules of the idle collector. */
export const IDLE_ADMISSION_POLICY_V1=schema.const;

/** 🧯️ Runs the idle collector with its planning mode carried to every effectful phase. */
export async function runIdleCacheCollectionV1(dryRun:boolean,ports:Readonly<{
 collectDependencies(dryRun:boolean):Promise<void>;
 collectStageTrash(dryRun:boolean):Promise<void>;
 retire():Promise<void>;
}>,selected?:readonly string[]):Promise<void>{
 if(selected===undefined||selected.includes("dependencies"))await ports.collectDependencies(dryRun);
 if(selected===undefined||selected.includes("source-snapshots"))await ports.collectStageTrash(dryRun);
 if(!dryRun&&selected===undefined)await ports.retire();
}

/** 🛌️ What compaction on idle needs from the machine: the clock, the due rule of an image, the stamp of the last compaction, and the in-place reclaim, which takes the exclusive lease of the image with one non-waiting try (so it only runs when this process was the last holder) and ends with the receipt the product prints. */
export type IdleCompactionPortsV1=Readonly<{
 now():number;
 due(partition:string):boolean;
 lastAt(partition:string):number|undefined;
 stamp(partition:string,at:number):void;
 reclaim(partition:string,signal:AbortSignal):Promise<Readonly<{outcome:"reclaimed";beforeBytes:number;afterBytes:number}|{outcome:"skipped";reason:string}>>;
}>;
/** 🛌️ What happened to one image: `compacted` (blocks returned), `not-due`, `too-soon` (the minimum interval since its last compaction has not passed), `busy` (another holder keeps the image, nothing was touched and nobody waited) or `failed`. */
export type IdleCompactionOutcomeV1=Readonly<{partition:string;result:"compacted"|"not-due"|"too-soon"|"busy"|"failed";beforeBytes?:number;afterBytes?:number;message?:string}>;

/** 🧭️ The images worth a try now, in the given order: due by the bloat rule and last compacted at least `minimumIntervalMilliseconds` ago. Pure; the Python oracle of the tests agrees. */
export function planIdleCompactionV1(rows:readonly Readonly<{partition:string;due:boolean;lastAt:number|undefined}>[],now:number,minimumIntervalMilliseconds:number):readonly Readonly<{partition:string;verdict:"try"|"not-due"|"too-soon"}>[]{
 return rows.map(row=>({partition:row.partition,verdict:!row.due?"not-due":row.lastAt!==undefined&&now-row.lastAt<minimumIntervalMilliseconds?"too-soon":"try"}));
}

/** 🛌️ Compacts the images this process was the last holder of: for every image that the plan admits it tries the exclusive lease once and runs the bounded in-place reclaim (detach, attach through the UNMAP-capable stack, settle); an opener that arrives meanwhile waits on the existing lease and never fails, a holder that is still there makes the try end `busy` at once. The whole pass stops at `maximumMilliseconds` or when the caller cancels; only a completed cycle stamps the image, so a busy image is tried again at the next release. @see ../🚰️reclaim/🟦️.ts */
export async function compactOnIdleV1(input:Readonly<{partitions:readonly string[];ports:IdleCompactionPortsV1;minimumIntervalMilliseconds:number;maximumMilliseconds:number;signal?:AbortSignal}>):Promise<readonly IdleCompactionOutcomeV1[]>{
 const{ports}=input,signal=input.signal===undefined?AbortSignal.timeout(input.maximumMilliseconds):AbortSignal.any([input.signal,AbortSignal.timeout(input.maximumMilliseconds)]),out:IdleCompactionOutcomeV1[]=[];
 const plan=planIdleCompactionV1(input.partitions.map(partition=>({partition,due:ports.due(partition),lastAt:ports.lastAt(partition)})),ports.now(),input.minimumIntervalMilliseconds);
 for(const row of plan){
  if(row.verdict!=="try"){out.push({partition:row.partition,result:row.verdict});continue;}
  if(signal.aborted){out.push({partition:row.partition,result:"busy",message:"pass bound reached"});continue;}
  try{
   const receipt=await ports.reclaim(row.partition,signal);
   if(receipt.outcome==="reclaimed"){ports.stamp(row.partition,ports.now());out.push({partition:row.partition,result:"compacted",beforeBytes:receipt.beforeBytes,afterBytes:receipt.afterBytes});}
   else out.push({partition:row.partition,result:receipt.reason==="lease-timeout"||receipt.reason==="not-due"||receipt.reason==="retirement-pending"?"busy":"failed",message:receipt.reason});
  }catch(error){out.push({partition:row.partition,result:"failed",message:String((error as Error)?.message??error).slice(0,200)});}
 }
 return Object.freeze(out);
}

/** 🚪️ How the idle collector is admitted at the capacity gate, by the state of the disk: below the reserve it is queued with a priority class (a busy host never starves the collection that frees the disk), above it it stays opportunistic and never waits. Pure.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🚪️admission/🟦️.ts */
export function idleCollectorAdmissionPlanV1(belowReserve:boolean):Readonly<{immediate:boolean;priority?:string}>{
 return belowReserve?Object.freeze({immediate:false,priority:IDLE_ADMISSION_POLICY_V1.admission.belowReservePriority}):Object.freeze({immediate:true});
}

/** 🧭️ Whether the reclaim of one image runs, is queued or is skipped, and why (`reason` is a key of the schema texts): the one rule behind the line of `repo cache status` and the lines of `repo cache gc`. Below the reserve nothing is skipped for being unneeded or recent and a busy host queues the run; above it a busy host skips it; a running compiler limits the run to the online return of freed blocks. Pure.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🚪️admission/🟦️.ts */
export function imageReclaimVerdictV1(input:Readonly<{belowReserve:boolean;due:boolean;tooSoon:boolean;hostFree:boolean;compilersRunning:boolean}>):Readonly<{action:"run"|"queue"|"skip";onlineOnly:boolean;reason:"compilers-running"|"host-busy"|"not-due"|"too-soon"|null}>{
 if(!input.belowReserve&&!input.due)return{action:"skip",onlineOnly:false,reason:"not-due"};
 if(!input.belowReserve&&input.tooSoon)return{action:"skip",onlineOnly:false,reason:"too-soon"};
 if(!input.hostFree)return input.belowReserve?{action:"queue",onlineOnly:input.compilersRunning,reason:input.compilersRunning?"compilers-running":null}:{action:"skip",onlineOnly:false,reason:"host-busy"};
 return{action:"run",onlineOnly:input.compilersRunning,reason:input.compilersRunning?"compilers-running":null};
}

/** 🗣️ The reason of a verdict in one language (`en` or `de`) or in both. */
export function imageReclaimReasonTextV1(reason:keyof typeof IDLE_ADMISSION_POLICY_V1.reasons,language:"en"|"de"|"both"):string{
 const row=IDLE_ADMISSION_POLICY_V1.reasons[reason];return language==="both"?row.en+" / "+row.de:row[language];
}
