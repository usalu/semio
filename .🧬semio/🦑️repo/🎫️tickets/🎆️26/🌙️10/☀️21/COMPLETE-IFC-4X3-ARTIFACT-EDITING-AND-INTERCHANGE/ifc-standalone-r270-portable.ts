import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {source as preserveOpeningText} from "./ifc-opening-name-draft-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-opening-keep-text";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-opening-name-draft-overlay.ts"))),"36a9fe3f2eae8961c343a63e3ffad8306eb15b050ac24fccff0edbaeadd7fc30");
const before=readFileSync(app,"utf8");
assert.equal(hash(before),"862610c21a44fc49a4ce22520be0c09383962f17fcfed342266610f15e5a76ab");
const after=preserveOpeningText(before);
assert.equal(hash(after),"6c27ed7732cb9b4af608efb1d09ed00a30808ae9783945bcc04344779646cb79");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll("\\","/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
