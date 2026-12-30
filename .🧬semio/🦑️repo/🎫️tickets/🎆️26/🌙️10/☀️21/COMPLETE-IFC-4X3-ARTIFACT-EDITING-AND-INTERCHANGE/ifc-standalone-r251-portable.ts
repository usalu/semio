/** 🏃 Stages cheaper IFC2X3 measurement discovery for unmapped graphs. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {file,preimage,update} from "./ifc2x3-identity-measure-scan-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-measurement-scan";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-identity-measure-scan-overlay.ts"))),"560467c0591a5f3adad2e95fb3513206c56cdf51c64fe04b5807b681b83d294f");
const updated=update(),after=hash(updated);
assert.equal(after,"2d750bb73f01eae1176eb214e4ee32864e790c00b7d30451a8f04626e807ba3c");
export const updates=new Map([[file,updated]]);
export const plan=[{file:relative(process.cwd(),file).split("\\").join("/"),before:preimage,after,bytes:Buffer.byteLength(updated)}];
