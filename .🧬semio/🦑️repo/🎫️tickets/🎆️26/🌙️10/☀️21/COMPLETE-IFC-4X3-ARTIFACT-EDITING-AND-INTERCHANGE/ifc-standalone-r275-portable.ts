import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as applyGridVisibility} from "./ifc-grid-visibility-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-visibility";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-grid-visibility-overlay.ts"))),"a0689c4995e351dfb70cc4c8a8b3f5f2ef98149813465bd3b5aa37f2afb1f963");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"8b57169674e96520ecbedd1827059df38ab4f4e560bf5b22299b76df66feb90d");
const after=applyGridVisibility(before);
assert.equal(hash(after),"872c089cce166eef3a748ec60589cab80f5166f435ae4b7b9d833f87132fe877");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
