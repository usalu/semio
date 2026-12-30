import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve,sep} from "node:path";
import {updates as navigation} from "./ifc-diagnostic-navigation-v3-shadow.ts";
import {applyZipIdentity,applyZipIdentityApp} from "./ifc-zip-identity-overlay.ts";
import {protectPendingTextFields} from "./ifc-pending-text-field-transform.ts";

export const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app = resolve(prototype, "app.ts"), panel = resolve(prototype, "earlier-property-panel.ts"), zip = resolve(prototype, "ifc-zip.ts");
const digest = (source:string) => createHash("sha256").update(source).digest("hex");
assert.deepEqual([...navigation.keys()].sort(),[app,panel].sort());
const updates = new Map([
  [app, protectPendingTextFields(applyZipIdentityApp(navigation.get(app)!))],
  [panel, navigation.get(panel)!],
  [zip, applyZipIdentity(readFileSync(zip,"utf8"))],
]);
const plan = [...updates].map(([file,next]) => ({
  file:relative(process.cwd(),file).split(sep).join("/"),
  before:digest(readFileSync(file,"utf8")),
  after:digest(next),
  bytes:Buffer.byteLength(next),
}));
export {plan,updates};
if (import.meta.main) console.log(JSON.stringify({version:1,scope:"ifc-standalone-navigation-interchange",files:plan},null,2));
