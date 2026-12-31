/** 🧮 Compose IFC4 material capture over the authenticated R325 changes. */
import {resolve} from "node:path";
import {updates as upstream} from "./ifc-standalone-r325-portable.ts";
import {guardedMaterialCaptureNonAppUpdates,materialCaptureApp} from "./ifc4-material-capture-portable.ts";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),before=upstream.get(app);if(before===undefined)throw Error("R325 app missing");
export const updates=new Map(upstream);for(const [file,source] of guardedMaterialCaptureNonAppUpdates(upstream))updates.set(file,source);updates.set(app,materialCaptureApp(before));
