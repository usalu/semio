/** 🔒 Guard the R315 custody and exact direct-occurrence material delta. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {directOccurrenceMaterialUpdates} from "./ifc4-direct-occurrence-material-ui.ts";
import sharedPlan from "./ifc4-shared-type-material-plan.json";
import plan from "./ifc4-direct-occurrence-material-plan.json";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex");
export {plan};
export function guardedDirectOccurrenceMaterialUpdates(){
 for(const pin of sharedPlan){const file=resolve(process.cwd(),pin.file);if(!existsSync(file)||hash(readFileSync(file))!==pin.after)throw Error("occurrence material R315 base: "+pin.file)}
 const all=directOccurrenceMaterialUpdates(),result=new Map<string,string>();
 for(const pin of plan){const file=resolve(process.cwd(),pin.file),before=existsSync(file)?hash(readFileSync(file)):null,after=all.get(file);if(before!==pin.before||after===undefined||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes||relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/")!==pin.file)throw Error("occurrence material plan mismatch: "+pin.file);result.set(file,after)}return result;
}
