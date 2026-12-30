import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {axisReuse} from "./ifc-axis-reuse-overlay.ts";
import {source as geometryFocus} from "./ifc-geometry-focus-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-axis-cache-and-geometry-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"e8b5e7dcf105485e6e50449851fbd0a847dec0b3fa00385a7397309f49295c65");
for(const [file,pin] of [
 ["ifc-axis-reuse-overlay.ts","8b9d59d85e3d694e3fd43e17f522e1164ef17f4903ad55cfc9f38643fef51497"],
 ["ifc-geometry-focus-overlay.ts","05e5fff7d340c88065c848c95e0ae8d1e58d2c437742b5879e49d4419ba80dad"]
] as const)assert.equal(hash(readFileSync(join(import.meta.dirname,file))),pin);
const axis=axisReuse(before),geometry=geometryFocus(before);
assert.equal(hash(axis),"35b22cd9f2a37d562eec501f857aa4f5af8853c4119107ea79c1eb4d9f151ef9");
assert.equal(hash(geometry),"48e4b0b9c2d20efa1241bbc31683173b69962a0ecafaabfa41a16279d776862d");
const updated=axisReuse(geometry);
assert.equal(updated,geometryFocus(axis));
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(updated),bytes:Buffer.byteLength(updated)}];
