/** 📐 Exact IFC4 area authoring transaction. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {areaRelease} from "./ifc4-area-release.ts";
import areaPlan from "./ifc4-area-release-plan.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4-signed-area";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-area-release-plan.json"))),"14c9cfc8d4849d79d96ee9ade9fbd028f8ff57b042cf287bb88b2c3056e774ae");
const release=areaRelease();
export const updates=new Map([...release.updates].map(([file,source])=>[resolve(file),source]));
export const removals=new Map([...release.removals].map(([file,sha])=>[resolve(file),sha]));
export const plan=areaPlan.map(({path:file,before,after,bytes})=>({file,before,after,bytes}));
