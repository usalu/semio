import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as preserveOtherDrafts} from "./ifc-property-create-drafts-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-create-property-keep-drafts";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-property-create-drafts-overlay.ts"))),"0042360a3ea35c700636fd7ea1eb3a50808540e93131768723c368287ae61948");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"6d1da427c00fea9dbb88c2fd3cd017541e358d38c17b6662e8af6c88b2868ca5");
const after=preserveOtherDrafts(before);
assert.equal(hash(after),"862610c21a44fc49a4ce22520be0c09383962f17fcfed342266610f15e5a76ab");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
