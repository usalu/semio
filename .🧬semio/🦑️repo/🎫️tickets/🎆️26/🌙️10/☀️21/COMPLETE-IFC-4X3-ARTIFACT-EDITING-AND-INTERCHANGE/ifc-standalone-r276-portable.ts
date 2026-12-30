import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as applyGridIsolation} from "./ifc-grid-isolation-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-isolation";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-grid-isolation-overlay.ts"))),"9c0b64b48b9d19718f53bfe8cfa3f773e13f4ea7c63c316b77f69355948f4aae");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"872c089cce166eef3a748ec60589cab80f5166f435ae4b7b9d833f87132fe877");
const after=applyGridIsolation(before);
assert.equal(hash(after),"e43924d826d884d3201ebf1d7e2e5d6a13a3c1a5b4fdc3d4d1e4273aa43840c5");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
