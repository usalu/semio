/** 🏛️ Stages exact IFC2x3 rounded I-profile preview support. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {file,preimage,update} from "./ifc2x3-wellness-i-profile-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-rounded-i-profile";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-wellness-i-profile-overlay.ts"))),"da133f8044d7d28f7e3b751654414d15be9cb4a4af949d2c7ce9645645bf30d3");
const updated=update(),after=hash(updated);
assert.equal(after,"0a08d489dd00141e18b8ca6e4db9f9a27bf3886d845747a9afe8b96505d488b1");
export const updates=new Map([[file,updated]]);
export const plan=[{file:relative(process.cwd(),file).split("\\").join("/"),before:preimage,after,bytes:Buffer.byteLength(updated)}];
