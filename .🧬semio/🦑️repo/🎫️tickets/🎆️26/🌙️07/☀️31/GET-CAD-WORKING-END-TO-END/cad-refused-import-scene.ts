import {isDeepStrictEqual} from "node:util";

/** 🛡️ Compare the rendered scene observations surrounding a refused or cancelled import. */
export function cadRefusedImportSceneUnchangedV1(before:unknown,after:unknown):boolean{
 return Array.isArray(before)&&before.length>0&&Array.isArray(after)&&isDeepStrictEqual(before,after);
}
