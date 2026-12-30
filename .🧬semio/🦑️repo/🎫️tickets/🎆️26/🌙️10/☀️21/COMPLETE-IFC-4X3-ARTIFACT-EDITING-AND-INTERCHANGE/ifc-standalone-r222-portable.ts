/** 🧭 Stages opt-in authored circular IFC reference axes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {axisCircle,axisFile,preimage} from "./ifc-axis-circle-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-circular-reference-axes";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(axisFile,"utf8");
assert.equal(hash(source),preimage);
const updated=axisCircle(source);
const after=hash(updated);
assert.equal(after,"3ea4a7c31f342bd013bd43a9246e37cde1eccbafce2a287ae84f620516563bbe");
export const updates=new Map([[axisFile,updated]]);
export const plan=[{file:relative(process.cwd(),axisFile).split("\\").join("/"),before:preimage,after,bytes:Buffer.byteLength(updated)}];
