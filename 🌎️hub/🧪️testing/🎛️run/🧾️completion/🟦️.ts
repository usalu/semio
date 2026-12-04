import schema from "./🧬️schema/🔣️.json";
export const CAD_ROOT_COMPLETION_MARKER_V1=schema.definitions.Protocol.const.completionMarker;
/** 🧾️ Refuses a skipped or duplicated authenticated CAD scenario. */
export function requireCadRootCompletionV1(output:string):void {
 if(output.split(/\r?\n/u).filter(line=>line===CAD_ROOT_COMPLETION_MARKER_V1).length!==1)throw Error("Exactly one completed authenticated CAD root test required");
}

