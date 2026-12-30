/** ⌨️ Keeps document history shortcuts out of an active modal decision. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const root=dirname(app);
export const html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-modal-history-keys";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8"),before=hash(source);
assert.equal(before,"233e253ffce42136ad1fd33aa6bbe92e05bd6cdf8f8dd33f789d644c1065f7ac");
const anchor="  if (!action || action.disabled) return;";
assert.equal(source.split(anchor).length,2);
const updated=source.replace(anchor,'  if (!action || action.disabled || document.querySelector("dialog[open]")) return;');
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)}];
