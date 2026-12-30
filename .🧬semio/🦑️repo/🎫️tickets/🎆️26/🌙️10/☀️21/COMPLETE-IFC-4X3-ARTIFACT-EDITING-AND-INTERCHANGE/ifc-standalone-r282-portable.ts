/** 🔧 Composes the exact grid visibility and local draft retry corrections. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as lastVisibleBody} from "./ifc-grid-last-body-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-and-draft-retry";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-grid-last-body-overlay.ts"))),"b3160f1ebf3cc834157cfa4c60c1113cb8ea2eb8ef2d88aeb25bb55c3de69632");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"cd945fac36851f1e755db63238ad6f550cf2e3636a2716e5164682c720e90415");
const grid=lastVisibleBody(before);
assert.equal(hash(grid),"eb38efe8d418a9ab60b415a1ea16f666890774cf9349f2833c4ca7fb241bac8a");
const anchor='  void operate("draftSaving", async control => {\n    showDraft();';
assert.equal(grid.split(anchor).length,2);
const after=grid.replace(anchor,'  void operate("draftSaving", async control => {\n    if (draftMessage !== "draftConflict") showDraft();');
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
