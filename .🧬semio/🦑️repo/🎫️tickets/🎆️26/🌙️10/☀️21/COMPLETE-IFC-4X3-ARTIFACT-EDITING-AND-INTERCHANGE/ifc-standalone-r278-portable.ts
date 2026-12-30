import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as gridTagIndex} from "./ifc-grid-tag-index-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-tag-index";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-grid-tag-index-overlay.ts"))),"a1f18ffe6c0079256c8e25f4589cfc34b4d4ed0430fc07cf75dc9e58a4871b7d");
assert.equal(hash(readFileSync(app)),"e43924d826d884d3201ebf1d7e2e5d6a13a3c1a5b4fdc3d4d1e4273aa43840c5");
const target=join(root,"grid-axis-tags.ts"),before=readFileSync(target,"utf8");
assert.equal(hash(before),"24d6ae4e8336dc6ff5ad30dea58e905bd826f63c0b029db6baf775c918826e2f");
const after=gridTagIndex(before);
assert.equal(hash(after),"f62abac827f8b40810a5f54f5ffa3ea27e23abf3b5b472d2d7fd7d3955451fe6");
export const updates=new Map([[target,after]]);
export const plan=[{file:relative(process.cwd(),target).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
