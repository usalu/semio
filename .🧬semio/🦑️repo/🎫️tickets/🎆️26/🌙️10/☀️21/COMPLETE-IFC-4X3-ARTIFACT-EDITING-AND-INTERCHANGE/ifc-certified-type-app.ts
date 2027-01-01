/** 📦 Composes certified whole-body type previews with the native placed solid. */
import assert from "node:assert/strict";
import {dirname,relative,resolve,sep} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {authoredSolidAppUpdates} from "./ifc-authored-solid-app.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const module=relative(directory,resolve(import.meta.dirname,"ifc-certified-type-solid.ts")).split(sep).join("/");
export function certifiedTypeAppUpdates(...args:Parameters<typeof authoredSolidAppUpdates>){
 const updates=authoredSolidAppUpdates(...args);
let app=updates.get(appPath)!;
function replace(from:string,to:string){
 assert.equal(app.split(from).length,2,from);
 app=app.replace(from,()=>to);
}
app="import {addCertifiedIfcTypeSolids} from "+JSON.stringify(module)+";\n"+app;
replace("    const geometry = await previewIfc4x3Type(snapshot, slot.id, control);",`    let geometry = await previewIfc4x3Type(snapshot, slot.id, control);
    if (!check()) return;
    if(snapshot.entities.length<=4096&&geometry.diagnostics.some(row=>row.code==="geometry.type-unsupported-item"&&
      snapshot.entities.some(item=>item.id===row.entityIds[2]&&item.name==="IFCADVANCEDBREP"))){
      const raw=await texturePreviewSource(current.original,control,source.history).read();
      if (!check()) return;
      geometry=await addCertifiedIfcTypeSolids(snapshot,slot.id,raw,geometry,control);
    }`);
updates.set(appPath,app);
 return updates;
}
if(import.meta.main)await standaloneReleaseCommand({
 app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-certified-type-solid",
 updates:certifiedTypeAppUpdates(captureInstalledR372().installed),plan:[],planFile:"ifc-standalone-r377-plan.json",
});
