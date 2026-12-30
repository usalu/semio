/** 🔒 Guard IFC2X3 worker changes independently of app composition. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {layer2NonAppUpdates} from "./ifc2x3-layer-ui.ts";
import plan from "./ifc2x3-layer-plan.json";
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
export {plan};
export function guardedLayer2NonAppUpdates(editionSource:string){
 const updates=layer2NonAppUpdates(editionSource),result=new Map<string,string>();
 for(const pin of plan){const file=resolve(process.cwd(),pin.file),before=pin.file.endsWith("/edition.ts")?hash(editionSource):existsSync(file)?hash(readFileSync(file)):null,after=updates.get(file);if(before!==pin.before||after===undefined||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes||relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/")!==pin.file)throw Error("IFC2X3 layer plan mismatch: "+pin.file);result.set(file,after)}
 return result;
}
