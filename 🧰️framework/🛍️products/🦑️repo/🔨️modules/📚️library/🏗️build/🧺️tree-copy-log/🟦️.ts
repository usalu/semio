import {resolve} from "node:path";
import {TREE_COPY_POLICY_V1,type TreeCopyTraceRowV1} from "../../../../../../🔨️modules/📁️filesystem/🐜️tree-copy/🟦️.ts";
import {machinePathV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {appendServiceExitRowV1} from "../🏡️resident/🧾️exit-log/🟨️.mjs";

/** 📍️ Where this machine keeps the trace of its large folder copies: `.cache/f/tree-copy/exit.log` of this checkout, one JSON row per line. */
export const treeCopyTraceDirectoryV1=():string=>machinePathV1(resolve(import.meta.dirname,"../../../../../../.."),".cache","f","tree-copy");

/** 👣️ The trace port of a paced folder copy over the bounded row log of the resident service: the newest rows within the declared numbers, never a refusal of the copy.
 * @see ../🏡️resident/🧾️exit-log/🟨️.mjs */
export function treeCopyTraceV1(directory?:string):(row:TreeCopyTraceRowV1)=>void{
 return row=>{appendServiceExitRowV1(directory??treeCopyTraceDirectoryV1(),row,{maximumRows:TREE_COPY_POLICY_V1.traceMaximumRows,maximumBytes:TREE_COPY_POLICY_V1.traceMaximumBytes});};
}
