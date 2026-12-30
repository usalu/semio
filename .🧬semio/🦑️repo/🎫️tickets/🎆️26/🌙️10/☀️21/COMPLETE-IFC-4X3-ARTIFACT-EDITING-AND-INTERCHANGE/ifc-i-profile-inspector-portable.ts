/** 🔒 Guard I-profile inspection and the pager-composed localized panel. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {iProfileInspectorSource,iProfilePanelSource} from "./ifc-i-profile-inspector-overlay.ts";
import plan from "./ifc-i-profile-inspector-plan.json";
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
export {plan};
export function guardedIProfileInspectorUpdates(panelSource:string){
 const result=new Map<string,string>();
 for(const pin of plan){const file=resolve(process.cwd(),pin.file),before=pin.file.endsWith("/material-panel.ts")?panelSource:readFileSync(file,"utf8"),after=pin.file.endsWith("/material-panel.ts")?iProfilePanelSource(before):iProfileInspectorSource(before);if(hash(before)!==pin.before||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes||relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/")!==pin.file)throw Error("I profile inspector plan mismatch: "+pin.file);result.set(file,after)}
 return result;
}
