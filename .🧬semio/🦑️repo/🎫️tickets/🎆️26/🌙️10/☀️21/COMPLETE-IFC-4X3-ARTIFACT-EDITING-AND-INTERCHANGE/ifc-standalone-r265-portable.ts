import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as protectHistory} from "./ifc-undo-draft-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-history-draft-protection";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-undo-draft-overlay.ts"))),"9501171c5b3a19090c82478ad02e26a5ae7f439de12059e8097d79e1656986bd");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"9761cc5d91123021d0c1dc8aed7bf89295ba1271cfc3cc95ede9d7305d33dfbd");
const after=protectHistory(before);
assert.equal(hash(after),"5a9f2bb62988e00cc2326242343b5f5124bfbba35cd6a16738e168ac86fcd81d");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
