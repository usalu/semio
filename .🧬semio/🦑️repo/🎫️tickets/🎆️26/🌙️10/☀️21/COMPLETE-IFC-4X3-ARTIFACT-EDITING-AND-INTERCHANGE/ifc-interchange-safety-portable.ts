import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve,sep} from "node:path";
import {applyZipIdentity,applyZipIdentityApp} from "./ifc-zip-identity-overlay.ts";
import {protectPendingTextFields} from "./ifc-pending-text-field-transform.ts";

export const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const sha = (source:string) => createHash("sha256").update(source).digest("hex");
export const updates = new Map<string,string>();
const transforms: ReadonlyArray<readonly [string, (source:string) => string]> = [
  ["app.ts", (source:string) => protectPendingTextFields(applyZipIdentityApp(source))],
  ["ifc-zip.ts", applyZipIdentity],
];
export const plan = transforms.map(([name, apply]) => {
  const file=resolve(prototype,name);
  const old=readFileSync(file,"utf8");
  const next=apply(old);
  updates.set(file,next);
  return {file:relative(process.cwd(),file).split(sep).join("/"),before:sha(old),after:sha(next),bytes:Buffer.byteLength(next)};
});
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-interchange-safety",files:plan},null,2));
