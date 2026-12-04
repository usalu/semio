import type {ComponentRosterEntryV1} from "../../🪢️revision-graph/🟨️.mjs";

export const COMPONENT_ROSTER_PATH_V1:string;
export const COMPONENT_KERNEL_PATH_V1:string;
/** 📋️ Supplies the ordered producer entry, components and manager Source files. */
export function producerComponentSourceFilesV1(entry:string|URL,roster:readonly ComponentRosterEntryV1[],managerFiles:readonly string[]):string[];
/** ✂️ Names the ignored sections of one relative policy path. */
export function ignoredImplementationSectionsV1(local:string):readonly string[]|undefined;
/** 🧬️ Locates the complete additional implementation Source roster. */
export function implementationAuthorityFilesV1():string[];
