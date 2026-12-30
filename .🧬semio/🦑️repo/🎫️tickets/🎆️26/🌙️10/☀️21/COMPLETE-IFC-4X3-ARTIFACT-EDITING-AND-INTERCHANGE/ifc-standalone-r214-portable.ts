/** 🔺 Installs the proven directly placed IFC curvilinear triangle preview. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { path, pre, triangleSource } from "./ifc-curvilinear-triangle-overlay.ts";

const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(prototype,"app.ts"),html=join(prototype,"index.html"),build=join(prototype,"build.ts");
export const scope="ifc-standalone-three-arc-profile";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(path,"utf8");
assert.equal(hash(source),pre);
const body=triangleSource(source);
export const updates=new Map([[path,body]]);
export const plan=[{file:relative(process.cwd(),path).split("\\").join("/"),before:pre,after:hash(body),bytes:Buffer.byteLength(body)}];
