/** 📐 Stages bounded IFC2X3 measurement with provably identity mapping. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {file,preimage,update} from "./ifc2x3-identity-measure-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-identity-measurement";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-identity-measure-overlay.ts"))),"dc16599748dd02dba461932ea83c40d4a7c68adfa21d0b0f324026c75c7a235d");
const updated=update(),after=hash(updated);
assert.equal(after,"71f9f68559621d7ee18a0a2a93229a2eddc42a81a7cad2e23039da21f00bc372");
export const updates=new Map([[file,updated]]);
export const plan=[{file:relative(process.cwd(),file).split("\\").join("/"),before:preimage,after,bytes:Buffer.byteLength(updated)}];
