/** 🔒 Guard every preimage and postimage of the IFC4 type material candidate. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative} from "node:path";
import {inheritedMaterialUpdates} from "./ifc4-inherited-material-ui.ts";
import plan from "./ifc4-inherited-material-plan.json";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex");
export {plan};
export function guardedInheritedMaterialUpdates(){
 const updates=inheritedMaterialUpdates();if(updates.size!==plan.length)throw Error("inherited material plan size");let i=0;
 for(const [file,after] of updates){const pin=plan[i++]!,path=relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before=existsSync(file)?hash(readFileSync(file)):null;if(path!==pin.file||before!==pin.before||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes)throw Error("inherited material plan mismatch: "+path)}return updates;
}
