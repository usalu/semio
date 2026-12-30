import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {fitVisibleGrid} from "./ifc-mixed-grid-fit-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-fit-visible-grids";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"7fcd6694f9bb10103c90b91acbfd619297ea0e484ddae12547e107a500c57f54");
const after=fitVisibleGrid(before);
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
