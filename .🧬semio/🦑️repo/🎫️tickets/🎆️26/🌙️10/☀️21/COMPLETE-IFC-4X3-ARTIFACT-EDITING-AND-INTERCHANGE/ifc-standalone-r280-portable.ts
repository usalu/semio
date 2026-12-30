import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as gridKeyboardGuidance} from "./ifc-grid-keyboard-guidance-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-grid-keyboard-guidance";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-grid-keyboard-guidance-overlay.ts"))),"951687ce03b8475a7403e106328a5637b0b092f2bcc2302e2e82c4e05bb990ec");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"e43924d826d884d3201ebf1d7e2e5d6a13a3c1a5b4fdc3d4d1e4273aa43840c5");
const after=gridKeyboardGuidance(before);
assert.equal(hash(after),"cd945fac36851f1e755db63238ad6f550cf2e3636a2716e5164682c720e90415");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
