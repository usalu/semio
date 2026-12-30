import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as preserveName} from "./ifc-property-noop-name-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-scalar-noop-name";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-property-noop-name-overlay.ts"))),"c506b73ed40760d77a0b5ee5f069134582afeef5d20d69ef7a922e87433976de");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"e07bc25dffeb038d9dc478e4e713ec64a517d3d7d9318451be343596e43cd5c4");
const after=preserveName(before);
assert.equal(hash(after),"7fcd6694f9bb10103c90b91acbfd619297ea0e484ddae12547e107a500c57f54");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
