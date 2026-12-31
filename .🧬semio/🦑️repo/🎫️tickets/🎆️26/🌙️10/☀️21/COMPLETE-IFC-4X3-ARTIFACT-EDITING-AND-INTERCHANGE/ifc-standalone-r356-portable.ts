/** 📦 Composes the isolated IFC4 native column quantity release candidate. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as wall} from "./ifc-standalone-r355-portable.ts";
import {columnQtoPropertiesUpdates} from "./ifc4-column-qto-properties-overlay.ts";
import {columnQtoUiUpdates} from "./ifc4-column-qto-ui-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const updates=columnQtoUiUpdates(columnQtoPropertiesUpdates(wall));
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-column-quantity-publication",updates,plan,planFile:"ifc-standalone-r356-plan.json",
});
