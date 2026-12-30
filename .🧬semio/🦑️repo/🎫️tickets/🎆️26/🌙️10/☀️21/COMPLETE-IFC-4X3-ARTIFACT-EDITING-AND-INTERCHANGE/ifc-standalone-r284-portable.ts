/** 📐 Exact IFC4 volume authoring transaction. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {volumeRelease} from "./ifc4-volume-release.ts";
import volumePlan from "./ifc4-volume-release-plan.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4-signed-volume";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-volume-release-plan.json"))),"ad5be5e2d9aeef2eebce7e5896bca78071c028ab524db08b8fc78ccfd6a91ad2");
const release=volumeRelease();
export const updates=new Map([...release.updates].map(([file,source])=>[resolve(file),source]));
export const removals=new Map([...release.removals].map(([file,sha])=>[resolve(file),sha]));
export const plan=volumePlan.map(({path:file,before,after,bytes})=>({file,before,after,bytes}));
