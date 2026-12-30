import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as protectLargeHistoryDrafts} from "./ifc-history-large-draft-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-history-large-drafts";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-history-large-draft-overlay.ts"))),"a946a83057911547958964ff3831a1e64f32ad9aea1c34576548ffae1691de2b");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"ffde0704791eaceea724409600ce7c62e949a95c2ea2024b83fc41366a297a90");
const after=protectLargeHistoryDrafts(before);
assert.equal(hash(after),"8b57169674e96520ecbedd1827059df38ab4f4e560bf5b22299b76df66feb90d");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
