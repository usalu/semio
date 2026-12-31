/** 🔒 Guard non-app IFC4 material capture against exact source bytes. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {resolve} from "node:path";
import {materialCaptureUpdates,materialCaptureApp} from "./ifc4-material-capture-ui.ts";
import plan from "./ifc4-material-capture-plan.json";
export {materialCaptureApp,plan};
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
export function guardedMaterialCaptureNonAppUpdates(context:ReadonlyMap<string,string>=new Map()){
 const candidates=materialCaptureUpdates(),result=new Map<string,string>();
 for(const row of plan){if(row.file.endsWith("/app.ts"))continue;const path=resolve(row.file),before=context.has(path)?context.get(path)!:existsSync(path)?readFileSync(path,"utf8"):null,after=candidates.get(path);if((before===null?null:hash(before))!==row.before||after===undefined||hash(after)!==row.after||Buffer.byteLength(after)!==row.bytes)throw Error("material capture guard: "+row.file);result.set(path,after)}return result;
}
