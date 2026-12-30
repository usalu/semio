import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⚙️ The authored admission and reclaim-verdict rules of the idle collector. */
export const IDLE_ADMISSION_POLICY_V1=schema.const;

/** 🧯️ Runs the idle collector with its planning mode carried to every effectful phase. */
export async function runIdleCacheCollectionV1(dryRun:boolean,ports:Readonly<{
 collectDependencies(dryRun:boolean):Promise<void>;
 collectStageTrash(dryRun:boolean):Promise<void>;
 packRuns(dryRun:boolean):Promise<void>;
 retire():Promise<void>;
}>,selected?:readonly string[]):Promise<void>{
 if(selected===undefined||selected.includes("dependencies"))await ports.collectDependencies(dryRun);
 if(selected===undefined||selected.includes("source-snapshots"))await ports.collectStageTrash(dryRun);
 if(selected===undefined||selected.includes("run-records"))await ports.packRuns(dryRun);
 if(!dryRun&&selected===undefined)await ports.retire();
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
