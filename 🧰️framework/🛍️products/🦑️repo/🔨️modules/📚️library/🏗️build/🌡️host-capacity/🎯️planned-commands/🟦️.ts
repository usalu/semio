/** 🎯️ The commands whose graph is planned by the host service: their process only executes, so its capacity estimate never includes a planning, assembly or graph rebuild phase. */
export const PLANNED_COMMANDS_V1:readonly string[]=Object.freeze(["run","run-many","affected","exec","watch","inputs"]);

/** 🧮️ The global phase classes learned from the per-invocation planners that no longer exist in clients. */
export const PLANNER_PHASE_CLASSES_V1:readonly string[]=Object.freeze(["phase:assembly","phase:plan","phase:rebuild"]);

/** 🦀️ The commands that run an external tool and never plan a graph: their capacity estimate is that of the tool alone (its jobs times the learned footprint of one job), never the constant planning or assembly floor that graph runs learned, which would make a cargo run need more memory than the host can spare at any job count. */
export const PHASELESS_COMMANDS_V1:readonly string[]=Object.freeze(["cargo","command"]);

/** 🧹️ The capacity operations that only prepare themselves and never read or plan a graph (cache collection, deduplication, clearing): the `assembly` and `plan` sizes learned from graph runs say nothing about them, so their reservation is the one their own class measured; a graph build still asks for its memory when it starts. */
export const UNPLANNED_OPERATIONS_V1:readonly string[]=Object.freeze(["maintenance"]);

/** 🪜️ The learned global phase classes that the estimate of one run leaves out: all of them for a run planned by the host service or a command that never plans a graph, the preparing ones for an operation of `UNPLANNED_OPERATIONS_V1`, none otherwise. Pure.
 * @see ../🧪️tests/🧹️maintenance-phases/🟦️.ts */
export function excludedPhaseClassesV1(operation:string,planned:boolean):readonly string[]{
 if(planned||PHASELESS_COMMANDS_V1.includes(operation))return PLANNER_PHASE_CLASSES_V1;
 return UNPLANNED_OPERATIONS_V1.includes(operation)?PLANNER_PHASE_CLASSES_V1.filter(name=>name!=="phase:rebuild"):[];
}
