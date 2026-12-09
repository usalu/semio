import {observeTreeMegabytesV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import type {MemorySampleV1} from "../../🛡️resilience/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The rule of `MemoryBudget` in the replica schema.
 * @see ../🧬️schema/🔣️.json */
export type MemoryBudgetRuleV1=Readonly<{baseMegabytes:number;megabytesPerThousandPaths:number;sampleMilliseconds:number}>;

/** 🧠️ What one sample of the process says against its budget: the sample, and whether the footprint is above the budget. */
export type MemoryVerdictV1=Readonly<{sample:MemorySampleV1;over:boolean}>;

const megabyte=1048576;

/** 💶️ The megabytes the daemon may hold for a path book of `paths` paths: the base plus the share of every thousand paths, rounded up. */
export function memoryBudgetMegabytesV1(paths:number,rule:MemoryBudgetRuleV1=schema.definitions.MemoryBudget.const):number{
 return Math.ceil(rule.baseMegabytes+rule.megabytesPerThousandPaths*paths/1000);
}

/** 🔬️ Reads the own footprint through the host-capacity observer (alone, without descendants), the heap and the resident set; `footprint` falls back to the resident set when the platform cannot say. Read-only and never throws. */
export async function sampleMemoryV1(paths:number,observe:(pid:number)=>Promise<number|null>=ownFootprintMegabytesV1,rule:MemoryBudgetRuleV1=schema.definitions.MemoryBudget.const):Promise<MemoryVerdictV1>{
 const usage=process.memoryUsage(),resident=Math.round(usage.rss/megabyte),heap=Math.round(usage.heapUsed/megabyte),found=await observe(process.pid).catch(()=>null),footprint=found??resident,budget=memoryBudgetMegabytesV1(paths,rule);
 return {sample:{footprintMegabytes:footprint,heapMegabytes:heap,residentMegabytes:resident,budgetMegabytes:budget},over:footprint>budget};
}

/** 🫧️ The footprint of one process alone: `phys_footprint` on macOS, proportional plus swapped set on Linux, private commit on Windows. */
export const ownFootprintMegabytesV1=(pid:number):Promise<number|null>=>observeTreeMegabytesV1(pid,undefined,undefined,undefined,undefined,"footprint",undefined,{attached:[],excluded:new Set<number>(),alone:true});
